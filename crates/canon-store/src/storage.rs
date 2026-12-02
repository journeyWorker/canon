//! Where canon keeps its records, and the one `canon.yaml` key that is left of it.
//!
//! Placement is fixed and cannot be configured: `task`, `handoff` and `run` live in the
//! work tree's own sqlite file ([`HOT_DB`], never committed), every other record kind in the
//! git ledger ([`LEDGER_ROOT`], with the superseded versions in `.canon/archive`).
//! [`placement`] is the one place that says which. The only setting is `storage:`:
//!
//! ```yaml
//! storage:
//!   mode: local        # the only mode, and the value when the key is absent
//!   attachments: git   # git (default) or lfs: how evidence bytes under .canon/artifacts go into git
//! ```
//!
//! The keys of the settings this key replaced (`tiers`, `routing`, `aging`, `artifact_store`)
//! are refused ([`StorageError::OldKey`]); `canon migrate` rewrites the file.

use canon_model::envelope::RecordKind;
use canon_model::paths;

/// The ledger of the ten committed record kinds, relative to the repository root.
pub const LEDGER_ROOT: &str = paths::LEDGER_DIR;

/// The work tree's sqlite file for `task`, `handoff` and `run`, relative to the repository root.
pub const HOT_DB: &str = paths::HOT_DB_FILE;

/// The keys of the placement settings canon no longer reads, in the order a refusal names the first of.
pub const OLD_KEYS: [&str; 4] = ["tiers", "routing", "aging", "artifact_store"];

/// Which store a record kind lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Placement {
    /// The git ledger under [`LEDGER_ROOT`].
    Ledger,
    /// The sqlite file [`HOT_DB`].
    Hot,
}

impl Placement {
    /// `ledger` or `hot`: the `store` value of a purge report and the `source_tier` of a report row.
    pub const fn as_str(self) -> &'static str {
        match self {
            Placement::Ledger => "ledger",
            Placement::Hot => "hot",
        }
    }
}

/// The store `kind` lives in.
pub const fn placement(kind: RecordKind) -> Placement {
    match kind {
        RecordKind::Task | RecordKind::Handoff | RecordKind::Run => Placement::Hot,
        _ => Placement::Ledger,
    }
}

/// How the bytes behind an evidence digest go into git.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Attachments {
    /// Plain files under `.canon/artifacts/sha256`.
    #[default]
    Git,
    /// The same files, which git's LFS filter turns into pointers on `git add`.
    Lfs,
}

impl Attachments {
    pub const fn as_str(self) -> &'static str {
        match self {
            Attachments::Git => "git",
            Attachments::Lfs => "lfs",
        }
    }
}

/// `canon.yaml`'s `storage:` block, resolved. An absent block is [`StorageConfig::default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StorageConfig {
    pub attachments: Attachments,
}

/// Why `canon.yaml` cannot be read as a storage setting. `field()` is the key that is wrong.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("canon.yaml does not parse: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("canon.yaml has the removed `{key}:` key; run `canon migrate`")]
    OldKey { key: &'static str },
    #[error("canon.yaml `{field}` is not a valid storage setting ({expected})")]
    Invalid { field: String, expected: &'static str },
}

impl StorageError {
    /// The `canon.yaml` key the refusal names, when it names one.
    pub fn field(&self) -> Option<&str> {
        match self {
            StorageError::Yaml(_) => None,
            StorageError::OldKey { key } => Some(key),
            StorageError::Invalid { field, .. } => Some(field),
        }
    }
}

impl StorageConfig {
    /// Read the storage setting of a `canon.yaml` text. Every other top-level key is not this module's and is ignored.
    pub fn from_yaml(canon_yaml: &str) -> Result<Self, StorageError> {
        let root: serde_yaml::Value = serde_yaml::from_str(canon_yaml)?;
        let Some(root) = root.as_mapping() else { return Ok(Self::default()) };
        if let Some(key) = OLD_KEYS.into_iter().find(|key| root.contains_key(*key)) {
            return Err(StorageError::OldKey { key });
        }
        let Some(block) = root.get("storage") else { return Ok(Self::default()) };
        let invalid = |field: &str, expected| StorageError::Invalid { field: field.to_string(), expected };
        let Some(block) = block.as_mapping() else { return Err(invalid("storage", "a mapping of `mode` and `attachments`")) };
        let mut config = Self::default();
        for (key, value) in block {
            match key.as_str() {
                Some("mode") => {
                    if value.as_str() != Some("local") {
                        return Err(invalid("storage.mode", "`local`"));
                    }
                }
                Some("attachments") => {
                    config.attachments = match value.as_str() {
                        Some("git") => Attachments::Git,
                        Some("lfs") => Attachments::Lfs,
                        _ => return Err(invalid("storage.attachments", "`git` or `lfs`")),
                    };
                }
                Some(other) => return Err(invalid(&format!("storage.{other}"), "only `mode` and `attachments` are known")),
                None => return Err(invalid("storage", "keys are strings")),
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_puts_task_handoff_run_in_the_hot_file_and_the_other_ten_in_the_ledger() {
        let hot: Vec<_> = RecordKind::ALL.into_iter().filter(|kind| placement(*kind) == Placement::Hot).collect();
        assert_eq!(hot, [RecordKind::Task, RecordKind::Run, RecordKind::Handoff]);
        assert_eq!(RecordKind::ALL.len() - hot.len(), 10);
    }

    #[test]
    fn no_storage_key_is_local_mode_with_git_attachments() {
        assert_eq!(StorageConfig::from_yaml("language: en\n").unwrap(), StorageConfig { attachments: Attachments::Git });
        assert_eq!(StorageConfig::from_yaml("").unwrap(), StorageConfig::default());
    }

    #[test]
    fn the_closed_values_parse_and_anything_else_names_its_key() {
        assert_eq!(StorageConfig::from_yaml("storage: { mode: local, attachments: lfs }\n").unwrap().attachments, Attachments::Lfs);
        assert_eq!(StorageConfig::from_yaml("storage: { mode: local }\n").unwrap().attachments, Attachments::Git);
        for (yaml, field) in [
            ("storage: { mode: remote }\n", "storage.mode"),
            ("storage: { attachments: s3 }\n", "storage.attachments"),
            ("storage: { colour: red }\n", "storage.colour"),
            ("storage: local\n", "storage"),
        ] {
            let err = StorageConfig::from_yaml(yaml).unwrap_err();
            assert_eq!(err.field(), Some(field), "{yaml}");
        }
    }

    #[test]
    fn each_removed_key_is_refused_by_name() {
        for key in OLD_KEYS {
            let err = StorageConfig::from_yaml(&format!("{key}: {{}}\n")).unwrap_err();
            assert!(matches!(err, StorageError::OldKey { key: found } if found == key), "{key}");
        }
    }
}
