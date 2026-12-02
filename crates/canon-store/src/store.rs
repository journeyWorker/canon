//! `Store`: the two places canon keeps records, opened on demand.
//!
//! A repository's records are in the git ledger and in the work tree's sqlite file
//! ([`crate::storage::placement`] says which kind is where). The ledger is a directory and is
//! always there; the sqlite file is opened the first time a kind that lives in it is read or
//! written, so a command that only touches ledger kinds never opens it and runs when that file
//! is damaged. A file that cannot be opened is reported by the first use of it, not at
//! construction.
//!
//! [`Store::persist`], [`Store::query`] and [`Store::purge`] are the one path every caller
//! writes, reads and deletes records through; none branches on a kind itself.

use std::path::Path;
use std::sync::OnceLock;

use canon_model::envelope::{CanonRecord, RecordKind};

use crate::git_tier::GitTier;
use crate::sqlite_tier::SqliteTier;
use crate::storage::{placement, Placement, HOT_DB, LEDGER_ROOT};
use crate::tier::{is_purgeable_kind, PurgeCount, PurgeKind, RetiredKind, StoreError, StoredRecord, Tier, TierQuery, TierReadResult, WriteReceipt};

/// What a purge matched and deleted in one store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorePurgeReport {
    pub store: Placement,
    pub matched: usize,
    pub deleted: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeOutcome {
    pub kind: PurgeKind,
    pub before: chrono::DateTime<chrono::Utc>,
    pub dry_run: bool,
    pub stores: Vec<StorePurgeReport>,
}

/// Retention facade kept separate from ordinary query call sites so
/// destructive lifecycle operations have one explicit entry point.
#[derive(Debug)]
pub struct RetentionService<'a> {
    store: &'a Store,
}

impl<'a> RetentionService<'a> {
    pub fn new(store: &'a Store) -> Self {
        Self { store }
    }

    pub fn purge(&self, kind: PurgeKind, before: chrono::DateTime<chrono::Utc>, dry_run: bool) -> Result<PurgeOutcome, StoreError> {
        match kind {
            PurgeKind::Current(kind) => self.store.purge(kind, before, dry_run),
            PurgeKind::Retired(kind) => self.store.purge_retired(kind, before, dry_run),
        }
    }

    pub fn purge_plan_keys(&self, kind: PurgeKind, before: chrono::DateTime<chrono::Utc>) -> Result<Vec<String>, StoreError> {
        match kind {
            PurgeKind::Current(kind) => self.store.purge_plan_keys(kind, before),
            PurgeKind::Retired(kind) => self.store.purge_retired_plan_keys(kind, before),
        }
    }
}

#[derive(Debug)]
pub struct Store {
    ledger: GitTier,
    hot_path: std::path::PathBuf,
    /// Opened for a command that only reads: an absent file is read as empty and not created.
    read_only: bool,
    hot: OnceLock<Result<SqliteTier, String>>,
}

impl Store {
    /// The store of the repository at `repo`. Nothing is opened or created yet.
    pub fn new(repo: &Path, read_only: bool) -> Self {
        Self { ledger: GitTier::new(repo.join(LEDGER_ROOT)), hot_path: repo.join(HOT_DB), read_only, hot: OnceLock::new() }
    }

    /// The git ledger, for a caller that needs the git adapter itself (the plugin overlay's git-tree resolution).
    pub fn ledger(&self) -> &GitTier {
        &self.ledger
    }

    /// The path of the sqlite file, whether or not it exists.
    pub fn hot_path(&self) -> &Path {
        &self.hot_path
    }

    /// The sqlite tier, opened by the first call. A file that cannot be opened is [`StoreError::StoreUnavailable`], every time.
    pub fn hot(&self) -> Result<&SqliteTier, StoreError> {
        let opened = self.hot.get_or_init(|| {
            let opened = if self.read_only { SqliteTier::connect_for_read(&self.hot_path) } else { SqliteTier::connect(&self.hot_path) };
            opened.map_err(|err| match err {
                StoreError::StoreUnavailable { reason, .. } => reason,
                other => other.to_string(),
            })
        });
        opened.as_ref().map_err(|reason| StoreError::StoreUnavailable { store: Placement::Hot, reason: reason.clone() })
    }

    fn tier(&self, store: Placement) -> Result<&dyn Tier, StoreError> {
        match store {
            Placement::Ledger => Ok(&self.ledger),
            Placement::Hot => self.hot().map(|hot| hot as &dyn Tier),
        }
    }

    /// Write `record` to the store its kind lives in. A single-record batch, so [`Tier::write_batch`] is the one write path.
    pub fn persist<T: CanonRecord>(&self, record: &T) -> Result<WriteReceipt, StoreError> {
        let tier = self.tier(placement(T::KIND))?;
        let record_ref: &dyn StoredRecord = record;
        let mut receipts = tier.write_batch(std::slice::from_ref(&record_ref))?;
        Ok(receipts.remove(0))
    }

    /// What [`Self::persist`] would find for a `T`, without writing or creating anything: `Ok` when the ledger is a directory, or when the
    /// sqlite file is absent (the first write creates it) or opens.
    pub fn check_persist<T: CanonRecord>(&self) -> Result<(), StoreError> {
        match placement(T::KIND) {
            Placement::Ledger => Ok(()),
            Placement::Hot if !self.hot_path.exists() && self.hot_path.symlink_metadata().is_err() => Ok(()),
            Placement::Hot => SqliteTier::connect_for_read(&self.hot_path).map(drop).map_err(|err| match err {
                StoreError::StoreUnavailable { reason, .. } => StoreError::StoreUnavailable { store: Placement::Hot, reason },
                other => StoreError::StoreUnavailable { store: Placement::Hot, reason: other.to_string() },
            }),
        }
    }

    /// [`Self::persist`] for many records of one kind in one batch; receipts come back in `records`' order. An empty slice opens nothing.
    pub fn persist_many<T: CanonRecord>(&self, records: &[T]) -> Result<Vec<WriteReceipt>, StoreError> {
        if records.is_empty() {
            return Ok(Vec::new());
        }
        let tier = self.tier(placement(T::KIND))?;
        let refs: Vec<&dyn StoredRecord> = records.iter().map(|r| r as &dyn StoredRecord).collect();
        tier.write_batch(&refs)
    }

    /// Every record of `query.kind` (and at or after `query.since`) from the store its kind lives in, in `at` order.
    pub fn query(&self, query: &TierQuery) -> Result<TierReadResult, StoreError> {
        let mut result = self.tier(placement(query.kind))?.read(query)?;
        let kind = query.kind;
        result.records.sort_by_cached_key(|raw| crate::partition::record_order(kind, raw));
        Ok(result)
    }

    /// Delete the records of an allowlisted kind older than `before` from its store. `dry_run` only counts them.
    ///
    /// Apply mode runs a read-only pass before the delete, so a store that cannot answer is found before anything is removed.
    pub fn purge(&self, kind: RecordKind, before: chrono::DateTime<chrono::Utc>, dry_run: bool) -> Result<PurgeOutcome, StoreError> {
        if !is_purgeable_kind(kind) {
            return Err(StoreError::PurgeKindUnsupported { kind: kind.as_str().to_string() });
        }
        self.purge_stores(PurgeKind::Current(kind), vec![placement(kind)], before, dry_run)
    }

    /// [`Self::purge`] for a [`RetiredKind`]: its rows may sit in either store, so both are searched.
    pub fn purge_retired(&self, kind: RetiredKind, before: chrono::DateTime<chrono::Utc>, dry_run: bool) -> Result<PurgeOutcome, StoreError> {
        self.purge_stores(PurgeKind::Retired(kind), vec![Placement::Ledger, Placement::Hot], before, dry_run)
    }

    fn purge_stores(&self, kind: PurgeKind, stores: Vec<Placement>, before: chrono::DateTime<chrono::Utc>, dry_run: bool) -> Result<PurgeOutcome, StoreError> {
        let purge_one = |tier: &dyn Tier, dry_run: bool| -> Result<PurgeCount, StoreError> {
            match kind {
                PurgeKind::Current(kind) => tier.purge_before(kind, before, dry_run),
                PurgeKind::Retired(kind) => tier.purge_retired_before(kind, before, dry_run),
            }
        };
        let mut attached = Vec::with_capacity(stores.len());
        for store in stores {
            attached.push((store, self.tier(store)?));
        }
        let mut preflight = Vec::with_capacity(attached.len());
        for (store, tier) in &attached {
            let count = purge_one(*tier, true)?;
            preflight.push(StorePurgeReport { store: *store, matched: count.matched, deleted: 0 });
        }
        if dry_run {
            return Ok(PurgeOutcome { kind, before, dry_run, stores: preflight });
        }
        let matched_total = preflight.iter().map(|report| report.matched).sum();
        let mut reports = Vec::with_capacity(attached.len());
        for (store, tier) in attached {
            match purge_one(tier, false) {
                Ok(count) => reports.push(StorePurgeReport { store, matched: count.matched, deleted: count.deleted }),
                Err(err) => {
                    let deleted = reports.iter().map(|report: &StorePurgeReport| report.deleted).sum();
                    return Err(StoreError::PurgePartial { store, matched: matched_total, deleted, reason: err.to_string() });
                }
            }
        }
        Ok(PurgeOutcome { kind, before, dry_run, stores: reports })
    }

    /// The identity of every record [`Self::purge`] would remove, sorted and prefixed with its store.
    pub fn purge_plan_keys(&self, kind: RecordKind, before: chrono::DateTime<chrono::Utc>) -> Result<Vec<String>, StoreError> {
        if !is_purgeable_kind(kind) {
            return Err(StoreError::PurgeKindUnsupported { kind: kind.as_str().to_string() });
        }
        self.purge_keys_in(&[placement(kind)], |tier| tier.purge_keys(kind, before))
    }

    /// [`Self::purge_plan_keys`] for a [`RetiredKind`] (both stores, as [`Self::purge_retired`]).
    pub fn purge_retired_plan_keys(&self, kind: RetiredKind, before: chrono::DateTime<chrono::Utc>) -> Result<Vec<String>, StoreError> {
        self.purge_keys_in(&[Placement::Ledger, Placement::Hot], |tier| tier.purge_retired_keys(kind, before))
    }

    fn purge_keys_in(&self, stores: &[Placement], keys_of: impl Fn(&dyn Tier) -> Result<Vec<String>, StoreError>) -> Result<Vec<String>, StoreError> {
        let mut keys = Vec::new();
        for store in stores {
            for key in keys_of(self.tier(*store)?)? {
                keys.push(format!("{}:{key}", store.as_str()));
            }
        }
        keys.sort();
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use canon_model::envelope::{Actor, Envelope};
    use canon_model::ids::{RoleId, RunId};
    use canon_model::records::{Run, RunStatus};
    use chrono::{Duration, Utc};

    use super::*;

    fn run(at: chrono::DateTime<chrono::Utc>) -> Run {
        let actor = Actor::new("test-agent", RoleId::parse("implementer").unwrap());
        Run::new(Envelope::new(1, RecordKind::Run, at, actor), RunId::new(), None, None, RunStatus::Running, at, None)
    }

    #[test]
    fn a_run_lands_in_the_hot_file_and_nothing_lands_in_the_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), false);
        store.persist(&run(Utc::now())).unwrap();
        assert!(dir.path().join(HOT_DB).is_file());
        assert!(!dir.path().join(LEDGER_ROOT).join("kind=run").exists());
        assert_eq!(store.query(&TierQuery::kind(RecordKind::Run)).unwrap().records.len(), 1);
    }

    #[test]
    fn a_ledger_kind_never_opens_the_hot_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(HOT_DB)).unwrap();
        let store = Store::new(dir.path(), true);
        assert!(store.query(&TierQuery::kind(RecordKind::Evidence)).unwrap().records.is_empty());
        assert!(matches!(store.query(&TierQuery::kind(RecordKind::Task)), Err(StoreError::StoreUnavailable { store: Placement::Hot, .. })));
    }

    #[test]
    fn purge_removes_old_runs_from_the_hot_file_and_dry_run_only_counts() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), false);
        store.persist(&run(Utc::now() - Duration::days(40))).unwrap();
        store.persist(&run(Utc::now())).unwrap();
        let cutoff = Utc::now() - Duration::days(30);
        let dry = store.purge(RecordKind::Run, cutoff, true).unwrap();
        assert_eq!(dry.stores, [StorePurgeReport { store: Placement::Hot, matched: 1, deleted: 0 }]);
        let applied = store.purge(RecordKind::Run, cutoff, false).unwrap();
        assert_eq!(applied.stores, [StorePurgeReport { store: Placement::Hot, matched: 1, deleted: 1 }]);
        assert_eq!(store.query(&TierQuery::kind(RecordKind::Run)).unwrap().records.len(), 1);
    }

    #[test]
    fn purge_refuses_a_kind_outside_the_allowlist() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), false);
        assert!(matches!(store.purge(RecordKind::Evidence, Utc::now(), true), Err(StoreError::PurgeKindUnsupported { .. })));
    }
}
