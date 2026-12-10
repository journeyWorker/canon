//! The `PlanAdapter` for openspec change directories
//! (`openspec/changes/**`, s17's reference dialect). The change-directory
//! engine it drives lives in [`super::change_dir`], which canon's own
//! dialect shares.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use canon_model::ids::{ChangeId, TaskId};

use super::change_dir::{self, ChangeDirLayout};
use crate::plan_adapter::{
    resolve_path_source, PlanAdapter, PlanParseOutcome, PlanSourceConfig, PlanSourceHandle,
};
use crate::plan_writeback::{FlipDocOutcome, PlanTaskLocation, PlanWriteBack, WriteBackError};

/// The openspec dialect's layout.
pub(crate) const OPENSPEC_LAYOUT: ChangeDirLayout = ChangeDirLayout {
    brief: "proposal.md",
    missing_brief: "missing-proposal-md",
    actor: "canon-plan-import-openspec",
    nested: true,
    pointer_briefs: false,
};

#[derive(Debug)]
pub struct OpenspecPlanAdapter;

impl PlanAdapter for OpenspecPlanAdapter {
    fn dialect_id(&self) -> &'static str {
        "openspec"
    }

    /// `2` — this dialect's parse output changed for identical input
    /// when `s37-execution-graph-topology` taught
    /// [`parse_tasks_md`] to extract `depends_on` from the in-row
    /// `depends on <n>`/`after <n>` marker prose. An unchanged
    /// `tasks.md` therefore yields DIFFERENT `Task` records than it did
    /// before that change, which is exactly what this generation
    /// declares to the plan-import cursor
    /// (`canon-cli::plans::plan_source_cursor_id`) so the source is
    /// re-parsed rather than reported `skipped unchanged`.
    fn parse_version(&self) -> u32 {
        2
    }

    fn resolve_source(&self, config: &PlanSourceConfig) -> Option<PlanSourceHandle> {
        resolve_path_source(&config.root)
    }

    fn parse(&self, source: &PlanSourceHandle) -> PlanParseOutcome {
        let PlanSourceHandle::Path(root) = source;
        change_dir::parse_root(&OPENSPEC_LAYOUT, root)
    }

    /// Per discovered change dir, exactly the files [`parse_change_dir`]
    /// reads: `proposal.md`, `tasks.md`, `design.md` (its presence is a
    /// diagnostic) and `specs/**/spec.md`. Discovery never recurses
    /// beyond the change dirs' own level, so a source rooted at a
    /// repository root reads `openspec/changes/**` and nothing else —
    /// never `node_modules`, `target` or any other tree beside it.
    fn source_files(&self, source: &PlanSourceHandle) -> Vec<PathBuf> {
        let PlanSourceHandle::Path(root) = source;
        change_dir::layout_source_files(&OPENSPEC_LAYOUT, root)
    }

    /// Reads only the change dir whose basename is `change_id` (live or
    /// archived), never its siblings.
    fn parse_change(&self, source: &PlanSourceHandle, change_id: &ChangeId) -> PlanParseOutcome {
        let PlanSourceHandle::Path(root) = source;
        change_dir::parse_one(&OPENSPEC_LAYOUT, root, change_id)
    }
}

/// s35 `gate-plan-dialect-seam` (design D1): the openspec dialect owns
/// its on-disk layout for the evidence-gated flip too. `<root>/openspec/
/// changes/<change_id>/tasks.md` carries a task's rows; its
/// `tasks.vocab.yaml` sibling carries the S10 typed atoms — the SAME
/// paths `canon tasks done` hardcoded before s35, now owned here. The row
/// GRAMMAR itself is dialect-neutral (`crate::task_rows`); this impl
/// owns only WHERE the rows live and delegates the mutation to
/// [`format_line`].
impl PlanWriteBack for OpenspecPlanAdapter {
    fn locate_task(&self, root: &Path, task_id: &TaskId) -> Option<PlanTaskLocation> {
        change_dir::locate(&OPENSPEC_LAYOUT, root, task_id)
    }

    fn flip_task(
        &self,
        document: &str,
        task_id: &TaskId,
        evidence_note: &str,
    ) -> Result<FlipDocOutcome, WriteBackError> {
        change_dir::flip(document, task_id, evidence_note)
    }

    fn typed_atoms_path(&self, root: &Path, change_id: &ChangeId) -> Option<PathBuf> {
        Some(change_dir::change_dir(&OPENSPEC_LAYOUT, root, change_id).join("tasks.vocab.yaml"))
    }
}

/// The `proposal.md` of the change dir named `change_id` under a source
/// rooted at `root`, found the way [`discover_change_dirs`] finds change
/// dirs, a live dir before an archived one; `None` when neither holds
/// that file. `canon status` reads it as an external change's brief to
/// answer (0.17 D3), so status and `canon ingest-plans` agree on which
/// directory is the change.
pub fn proposal_path(root: &Path, change_id: &ChangeId) -> Option<PathBuf> {
    brief_path(&OPENSPEC_LAYOUT, root, change_id)
}

/// `layout`'s brief of the change dir named `change_id` under `root`,
/// a live dir before an archived one ([`proposal_path`]).
pub(crate) fn brief_path(
    layout: &ChangeDirLayout,
    root: &Path,
    change_id: &ChangeId,
) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = change_dir::discover_change_dirs(layout, root)
        .into_iter()
        .filter(|dir| dir.file_name() == Some(OsStr::new(change_id.as_str())))
        .collect();
    dirs.sort_by_key(|dir| change_dir::is_archived(dir));
    dirs.into_iter()
        .map(|dir| dir.join(layout.brief))
        .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::collections::BTreeSet;

    use canon_model::records::ChangeStatus;

    use super::*;
    use crate::plan_adapters::change_dir::DIAG_SPEC_DELTA_SCENARIO;

    #[test]
    fn dialect_id_is_openspec() {
        assert_eq!(OpenspecPlanAdapter.dialect_id(), "openspec");
    }

    /// `s38-evidence-bearing-memory`: this dialect gained `depends_on`
    /// extraction, so its parse output for an IDENTICAL `tasks.md`
    /// changed and its generation must be past `1` — otherwise
    /// `canon-cli::plans`'s cursor id is unchanged and `canon ingest-plans`
    /// reports `skipped unchanged` instead of re-parsing.
    #[test]
    fn parse_version_is_two_because_dependency_extraction_changed_this_dialects_output() {
        assert_eq!(OpenspecPlanAdapter.parse_version(), 2);
    }

    #[test]
    fn resolve_source_is_none_when_unconfigured() {
        assert!(OpenspecPlanAdapter
            .resolve_source(&PlanSourceConfig::default())
            .is_none());
    }

    #[test]
    fn resolve_source_wraps_a_configured_root() {
        let config = PlanSourceConfig {
            root: Some(PathBuf::from("/tmp/some-openspec-root")),
        };
        let source = OpenspecPlanAdapter.resolve_source(&config);
        assert_eq!(
            source,
            Some(PlanSourceHandle::Path(PathBuf::from(
                "/tmp/some-openspec-root"
            )))
        );
    }

    /// 0.16 D1: `proposal_path` finds a change's proposal.md in both
    /// root shapes discovery accepts, prefers a live dir over an archived
    /// one, and answers `None` for a change dir with no proposal.md.
    #[test]
    fn proposal_path_follows_discovery_and_prefers_the_live_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let changes = tmp.path().join("openspec/changes");
        for dir in [
            "add-login",
            "archive/add-login",
            "archive/old-change",
            "no-proposal",
        ] {
            fs::create_dir_all(changes.join(dir)).unwrap();
        }
        for dir in ["add-login", "archive/add-login", "archive/old-change"] {
            fs::write(changes.join(dir).join("proposal.md"), "## Why\nx\n").unwrap();
        }
        let id = |s: &str| ChangeId::parse(s).unwrap();
        assert_eq!(
            proposal_path(tmp.path(), &id("add-login")),
            Some(changes.join("add-login/proposal.md"))
        );
        assert_eq!(
            proposal_path(&changes, &id("add-login")),
            Some(changes.join("add-login/proposal.md")),
            "a changes dir passed directly"
        );
        assert_eq!(
            proposal_path(tmp.path(), &id("old-change")),
            Some(changes.join("archive/old-change/proposal.md"))
        );
        assert_eq!(proposal_path(tmp.path(), &id("no-proposal")), None);
        assert_eq!(proposal_path(tmp.path(), &id("absent")), None);
    }

    #[test]
    fn parse_over_a_nonexistent_root_is_an_honest_empty_outcome() {
        let source = PlanSourceHandle::Path(PathBuf::from("/tmp/definitely-does-not-exist-s17-p2"));
        assert_eq!(
            OpenspecPlanAdapter.parse(&source),
            PlanParseOutcome::empty()
        );
    }

    #[test]
    fn root_pointed_one_level_above_openspec_changes_surfaces_the_hint() {
        // s18 `loud-plan-import-diagnostics` spec: "root: pointed one
        // level above openspec/changes surfaces the hint" -- `root`
        // resolves to `tmp` (no `tmp/openspec/changes`), and `tmp`
        // directly contains a `changes` subdirectory with no
        // `proposal.md` of its own -- the EXACT near-miss signature the
        // SYNTHESIS reproduces.
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("changes")).unwrap();

        let outcome = OpenspecPlanAdapter.parse(&PlanSourceHandle::Path(tmp.path().to_path_buf()));
        assert_eq!(outcome.malformed.len(), 1);
        let entry = &outcome.malformed[0];
        assert_eq!(entry.reason, "missing-proposal-md");
        assert!(entry.path.ends_with("changes"), "path: {}", entry.path);
        assert_eq!(
            entry.path, "changes",
            "must be relative to `root`, never the tmpdir's absolute path"
        );
        let hint = entry
            .hint
            .as_deref()
            .expect("the `changes`-basename near-miss must carry the root hint");
        assert!(
            hint.contains("root:"),
            "hint must reference the `root:` config key: {hint}"
        );
        assert!(
            !hint.contains(tmp.path().to_str().unwrap()),
            "the hint text must never leak the tmpdir's absolute host path: {hint}"
        );
    }

    #[test]
    fn a_changes_named_directory_that_legitimately_is_a_change_is_never_hinted() {
        // s18 spec: "A changes-named directory that legitimately IS a
        // change is never hinted" -- a readable proposal.md makes this
        // an ordinary well-formed import, no malformed entry, no hint,
        // no special-casing of the basename.
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("changes");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("proposal.md"),
            "## Why\nA legitimately named change dir.\n",
        )
        .unwrap();

        let outcome = OpenspecPlanAdapter.parse(&PlanSourceHandle::Path(tmp.path().to_path_buf()));
        assert!(
            outcome.malformed.is_empty(),
            "a well-formed `changes` dir must never be flagged malformed: {:?}",
            outcome.malformed
        );
        assert!(
            outcome
                .changes
                .iter()
                .any(|c| c.change_id.as_str() == "changes"),
            "it must import as an ordinary Change record"
        );
    }

    /// A repository root (`root: .`, what `canon init` writes) holding
    /// one openspec change beside a large unrelated tree: a JS
    /// `node_modules` (including files named like plan documents), a
    /// build dir and sources.
    fn repo_with_unrelated_trees() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let write = |rel: &str, text: &str| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("openspec/changes/demo/proposal.md", "## Why\nA demo.\n");
        write(
            "openspec/changes/demo/tasks.md",
            "- [ ] 1 First\n- [x] 2 Second\n",
        );
        write("openspec/changes/demo/design.md", "# Design\n");
        write(
            "openspec/changes/demo/specs/cap/spec.md",
            "#### Scenario: x\n",
        );
        write("openspec/changes/other/proposal.md", "## Why\nAnother.\n");
        write("openspec/changes/archive/old/proposal.md", "## Why\nOld.\n");
        for pkg in 0..40 {
            for depth in ["", "lib/", "lib/deep/", "lib/deep/er/"] {
                write(
                    &format!("node_modules/pkg-{pkg}/{depth}index.js"),
                    "module.exports = 1;\n",
                );
            }
        }
        write("node_modules/pkg-0/proposal.md", "## Why\nnot a change\n");
        write("node_modules/pkg-0/tasks.md", "- [ ] 1 not a task\n");
        write(
            "node_modules/pkg-0/specs/x/spec.md",
            "#### Scenario: not a delta\n",
        );
        write("target/debug/build/out.txt", "x\n");
        write("src/main.ts", "export {}\n");
        tmp
    }

    /// 0.14 acceptance rerun G1: the plan-import cursor digests exactly
    /// the files the dialect reads, so with a repository-root source
    /// they are all under `openspec/changes/`, never `node_modules` or
    /// any other tree beside it.
    #[test]
    fn source_files_at_a_repository_root_never_leave_openspec_changes() {
        let tmp = repo_with_unrelated_trees();
        let root = tmp.path().to_path_buf();
        let files = OpenspecPlanAdapter.source_files(&PlanSourceHandle::Path(root.clone()));
        let relative: Vec<String> = files
            .iter()
            .map(|path| path.strip_prefix(&root).unwrap().display().to_string())
            .collect();
        assert_eq!(
            relative,
            [
                "openspec/changes/archive/old/proposal.md",
                "openspec/changes/demo/design.md",
                "openspec/changes/demo/proposal.md",
                "openspec/changes/demo/specs/cap/spec.md",
                "openspec/changes/demo/tasks.md",
                "openspec/changes/other/proposal.md",
            ]
        );
    }

    /// The same tree parses to the openspec changes alone: nothing under
    /// `node_modules` (even a `proposal.md`/`tasks.md`) becomes a change,
    /// a task or a diagnostic.
    #[test]
    fn parse_at_a_repository_root_reads_only_openspec_changes() {
        let tmp = repo_with_unrelated_trees();
        let outcome = OpenspecPlanAdapter.parse(&PlanSourceHandle::Path(tmp.path().to_path_buf()));
        let ids: BTreeSet<&str> = outcome
            .changes
            .iter()
            .map(|c| c.change_id.as_str())
            .collect();
        assert_eq!(ids, BTreeSet::from(["demo", "old", "other"]));
        assert_eq!(outcome.tasks.len(), 2);
        assert!(outcome.malformed.is_empty(), "{:?}", outcome.malformed);
        assert_eq!(
            outcome.unmapped.get(DIAG_SPEC_DELTA_SCENARIO),
            Some(&1),
            "only the change's own spec delta counts"
        );
    }

    /// `parse_change` (what `canon tasks done` re-imports) reads only the
    /// named change dir, live or archived.
    #[test]
    fn parse_change_reads_only_the_named_change() {
        let tmp = repo_with_unrelated_trees();
        let source = PlanSourceHandle::Path(tmp.path().to_path_buf());
        let demo = OpenspecPlanAdapter.parse_change(&source, &ChangeId::parse("demo").unwrap());
        assert_eq!(
            demo.changes
                .iter()
                .map(|c| c.change_id.as_str())
                .collect::<Vec<_>>(),
            ["demo"]
        );
        assert_eq!(demo.tasks.len(), 2);
        let old = OpenspecPlanAdapter.parse_change(&source, &ChangeId::parse("old").unwrap());
        assert_eq!(
            old.changes
                .iter()
                .map(|c| (c.change_id.as_str(), c.status))
                .collect::<Vec<_>>(),
            [("old", ChangeStatus::Archived)]
        );
        assert_eq!(
            OpenspecPlanAdapter.parse_change(&source, &ChangeId::parse("absent").unwrap()),
            PlanParseOutcome::empty()
        );
    }
}
