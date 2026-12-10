//! `canon migrate [--commit --plan-digest D] [--repo <dir>]` (0.17 D6; preview and commit 0.28 D6): moves a repo set
//! up by canon 0.16 or earlier onto the 0.17 layout, in one idempotent
//! command. The bare run prints the plan and its `planDigest` and writes
//! nothing; `--commit --plan-digest` applies exactly that plan. A second run finds nothing to move.
//!
//! # What it moves and writes
//! - **Spec roots.** A root still holding `<root>/features/kind=feature/`
//!   has it moved to `<root>/kind=feature/` (`git mv` inside a git work
//!   tree, a rename otherwise). A root at the repo-level `specs` (the
//!   0.16 default, also what an absent `specs:` key or an entry without
//!   `root:` meant then) moves to `.canon/specs`, from either layout, and
//!   `canon.yaml` records where it was as `specs.roots[].former_roots`, so
//!   the pin migration (`crate::migrate_legacy_pins`) still finds a
//!   scenario at a commit from before the move. Any other root stays where
//!   it is and only drops its `features/` level; no former root is needed
//!   there, because the lookup lists every `.feature` file under the
//!   root's directory at the pin.
//! - **Changes `canon changes create` wrote under openspec** move to
//!   `.canon/changes/<slug>/`, `proposal.md` renamed `brief.md` and
//!   `tasks.md` alongside ([`canon_written`]). The native source then
//!   re-imports each under the same change id, so its tasks
//!   (`<slug>#<n>`) and its adoption keep joining. Every other openspec
//!   change stays where it is and is named. The `{ dialect: openspec,
//!   root: . }` plans source `canon init` 0.16 wrote is removed when no
//!   change is left under it, with the `openspec/changes/.gitkeep` init
//!   created for it.
//! - **Approvals.** An external change whose `proposal.md` carries an
//!   `Approved:` line (0.16 recorded it there) gets a canon pointer brief,
//!   `.canon/changes/<change>/brief.md`, holding `Source:` and that line.
//!   The external file is not edited; the leftover line is named.
//! - **Skills.** `skills.providers` is written from the install lock when
//!   `canon.yaml` has no `skills:` key.
//! - **Storage.** The removed placement keys of `canon.yaml` (`tiers`, `routing`, `aging`, `artifact_store`) are deleted
//!   and `storage:` is written where `tiers:` was ([`crate::migrate_storage`]); what that drops from a Postgres or S3 setting
//!   is warned about (`STORAGE_ROWS_NOT_CARRIED`), and a setting whose records would be left where nothing reads them is refused.
//! - **Progress store** ([`crate::migrate_progress`], 0.51): the progress database moves from its pre-0.51 name to
//!   `.canon/progress.db` and canon's `.gitignore` line for it is replaced. It runs before every other step. In remote
//!   mode it is the only step `canon migrate` runs, and only while the old file is there.
//! - **Retired kinds.** The files under `kind=session/` and `kind=event/` (ledger, archive, `_staging`) and the rows of those
//!   two kinds in `.canon/progress.db` are deleted ([`crate::migrate_retired`], 0.49): the preview lists each file and counts the
//!   rows per kind, the plan digest covers both, and a repo without them has nothing to do for this step.
//! - **Hooks, scripts, stubs and the `AGENTS.md` block** ([`crate::legacy`], 0.28 and 0.49): the hook commands of
//!   `.claude/settings.json` and `.codex/hooks.json` whose command word alone changed get the 0.49 spelling; a line a word
//!   change would not mend (`create` with its `--id`, `task done`, `finding close`, an operand-less `brief show`, `brief check`
//!   or `skills show`, a removed option) is listed and left; the skill stub and the retrieve hook script of a canon older than
//!   0.49 are installed again; the canon block of `AGENTS.md` is replaced between its markers (markers that are not one pair
//!   leave it and the preview says why). `status`, `gate check` and `context` name the old retrieve hook in a warning and put
//!   `migrate` first in `meta.next` until then.
//! - **Gitignore.** The canon `.gitignore` lines the repo lacks are added
//!   ([`crate::init::scaffold_gitignore`]), and with `attachments: lfs` the LFS filter line of `.canon/artifacts/.gitattributes`.
//! - **Index.** The scenario index is rebuilt last with a full
//!   `canon inventory sync`, which rewrites any generation a reader would
//!   not (a pre-0.15 one without `scenario_digest`).
//!
//! # canon.yaml stays byte-identical elsewhere
//! Every edit is textual, the way `canon skills-install` edits `skills:`:
//! comments and line endings are kept, and the result is refused unless it
//! parses to exactly the intended change with every other key unchanged.
//!
//! # Refusals (exit `2`, nothing written)
//! A `canon.yaml` canon cannot read; uncommitted changes (untracked files
//! included) under a path it moves; a destination that already exists; a
//! change directory whose move could stop halfway ([`preflight_change`]);
//! a `canon.yaml` edit it cannot make safely.
//!
//! # A stopped run is finished by the next
//! `canon.yaml` is written atomically, after the moves, and the openspec
//! source's placeholder and directories go only after that write. The next
//! run finishes what a stopped one left: a root already at `.canon/specs`
//! while `canon.yaml` names `specs` gets its config edit, a
//! `.canon/changes/<id>/proposal.md` its rename, a moved change its
//! re-import ([`plan_unfinished`]). A failed `proposal.md` rename moves the
//! change directory back. The source is dropped only after every pointer
//! brief is written, and never while change material it has not read
//! remains under `openspec/changes/` ([`unread_material`]).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use canon_ingest::markdown::field;
use canon_ingest::plan_adapters::openspec::proposal_path;
use canon_ingest::{find_plan_adapter, PlanSourceHandle};
use canon_model::{paths, ChangeId, RecordKind};
use canon_store::git::GitCall;
use canon_store::tier::TierQuery;
use serde_yaml::Value;

use crate::cli_error::{CliError, CliErrorExt as _};
use crate::context::resolve_repo_root;
use crate::json_out::Report;
use crate::migrate_briefs;
use crate::migrate_names;
use crate::migrate_pins;
use crate::migrate_progress;
use crate::migrate_retired;
use crate::migrate_storage;
use crate::safety::{self, Effect, Mode};
use crate::skills::{self, Provider, ProviderOrigin};
use schemars::JsonSchema;
use serde::Serialize;

/// The spec root 0.16 defaulted to, and the one that moves into `.canon/`.
const OLD_DEFAULT_ROOT: &str = "specs";

/// `proposal.md` as `canon changes create` wrote it from 0.14 through 0.16,
/// up to and including the `## What Changes` comment.
fn scaffold_proposal(title: &str) -> String {
    format!(
        "# {title}\n\n## Why\n\n{title}\n\n## What Changes\n\n<!-- What this change adds or changes, and the scenarios it covers (`@subject` tag, failure paths included). -->\n"
    )
}

/// `tasks.md` as `canon change new` wrote it from 0.14 through 0.16: the bytes of that canon, which name its command words.
fn scaffold_tasks(title: &str) -> String {
    format!(
        "# Tasks: {title}\n\n<!-- One checkbox row per task, numbered: `- [ ] 1 Write the failure-path scenarios`. Each row imports as task `<slug>#<n>`; flip it with `canon gate task` once evidence exists, never by hand. -->\n"
    )
}

/// One spec root to move.
#[derive(Debug, Clone)]
struct RootMove {
    id: String,
    /// The directory moved: `<root>/features/kind=feature` or, for a root
    /// at `specs` already on the new layout, `specs/kind=feature`. `None`
    /// when an interrupted run already moved it and only the `canon.yaml`
    /// edit is left.
    from: Option<PathBuf>,
    /// `<new root>/kind=feature`.
    to: PathBuf,
    /// The `canon.yaml` edit it needs, if any.
    config: Option<RootConfigEdit>,
    /// Directories left behind that are removed when empty, innermost
    /// first (`<root>/features`, then `specs` when the root moved).
    emptied: Vec<PathBuf>,
}

/// How [`RootMove`] changes `specs.roots`.
#[derive(Debug, Clone)]
enum RootConfigEdit {
    /// Entry `index` names `root:` explicitly: set it to `new_root` and
    /// add `former` to its `former_roots`.
    Entry {
        index: usize,
        new_root: String,
        former: String,
        explicit_root: bool,
    },
    /// No `specs:` key: append one root, id `root`, at `new_root`.
    Section { new_root: String, former: String },
}

/// One openspec change `canon changes create` wrote, to move.
#[derive(Debug, Clone)]
struct ChangeMove {
    change: ChangeId,
    from: PathBuf,
    to: PathBuf,
}

/// One canon pointer brief to write for an external change.
#[derive(Debug, Clone)]
struct PointerBrief {
    path: PathBuf,
    source: String,
    approval: String,
}

/// Everything one run would do ([`plan`]).
#[derive(Debug, Default)]
struct Plan {
    roots: Vec<RootMove>,
    changes: Vec<ChangeMove>,
    briefs: Vec<PointerBrief>,
    /// Changes an interrupted run left half-moved: `from` is
    /// `.canon/changes/<id>/proposal.md`, still to be renamed `to`,
    /// `brief.md`.
    renames: Vec<ChangeMove>,
    /// Changes already in `.canon/changes/` whose latest stored version
    /// still comes from the openspec import (an interrupted run moved them
    /// but did not re-import them), with their directory.
    reimport: Vec<(ChangeId, PathBuf)>,
    /// The `{ dialect: openspec, root: . }` source entry to remove, by
    /// its index in `plans.sources`.
    drop_source: Option<usize>,
    /// `openspec/changes/.gitkeep`, removed with that source.
    gitkeep: Option<PathBuf>,
    /// `canon.yaml` has no `plans:` key and change material stays under `openspec/changes/` after this run: the
    /// `{ dialect: openspec, root: . }` source to write, since 0.52 reads only the external plans `plans.sources` names (#178).
    add_source: bool,
    /// The scaffold comment lines of an earlier `canon init` to bring to the current ones (0.52 #182), numbered as in the file.
    comments: Vec<crate::scaffold_comments::Rewrite>,
    providers: Option<Vec<Provider>>,
    gitignore: Vec<&'static str>,
    /// `attachments: lfs` and `.canon/artifacts/.gitattributes` lacks the filter line.
    lfs_attributes: bool,
    /// What stays, said once each: changes left in place and why.
    left: Vec<String>,
    /// Paths it moves, checked for uncommitted changes.
    moved_paths: Vec<PathBuf>,
    /// The hooks, scripts, skill stubs and `AGENTS.md` block of an earlier canon it rewrites (0.28 D9, 0.49 F6).
    legacy: crate::legacy::Plan,
}

impl Plan {
    fn changes_files(&self) -> bool {
        !self.roots.is_empty()
            || !self.changes.is_empty()
            || !self.briefs.is_empty()
            || !self.renames.is_empty()
            || !self.reimport.is_empty()
            || self.drop_source.is_some()
            || self.add_source
            || !self.comments.is_empty()
            || self.providers.is_some()
            || !self.gitignore.is_empty()
            || self.lfs_attributes
            || !self.legacy.is_empty()
    }
}

/// `canon migrate`'s `data`: the plan, the steps it printed and, once it
/// rebuilt the scenario index, how many records that wrote.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MigrateReport {
    /// What the run planned, did and noted, one line each.
    pub steps: Vec<String>,
    /// Where `--commit` copied the files it rewrites or removes, repo-relative (`.canon/migrate-backup/<timestamp>`); absent when it copied none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_records_written: Option<usize>,
    /// The rebuild's own report when it found the corpus unclean (`MIGRATION_INCOMPLETE`, reason `INDEX`).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<crate::inventory::InventorySyncReport<'static>>")]
    pub index: Option<serde_json::Value>,
    #[serde(flatten)]
    pub plan: safety::Preview,
}

impl Report for MigrateReport {
    /// 1.1: the plan is `atip::plan::Preview` (`planDigest` is `sha256:` and 64 hex digits).
    const SCHEMA_VERSION: &'static str = "1.1";
}

/// What `plan` and the ledger and review steps would do, as plan effects
/// (`canon.yaml` is one `rewrite`; the files it moves are listed one by one).
#[expect(
    clippy::too_many_arguments,
    reason = "each argument is one part of the migration plan that the step prints or lists"
)]
fn effects(
    repo: &Path,
    plan: &Plan,
    progress: &migrate_progress::Step,
    names: &migrate_names::Plan,
    storage: &migrate_storage::Step,
    config_changes: bool,
    ledger: Vec<Effect>,
    pins: Option<&migrate_pins::Report>,
    index_changes: bool,
) -> Vec<Effect> {
    // The progress database moves first, then the renaming, as they run (0.51 F9, 0.30 `ledger-naming`).
    let mut out = progress.effects();
    out.extend(names.effects());
    for root in &plan.roots {
        if let Some(from) = &root.from {
            out.push(
                Effect::path("move", rel(repo, from)).detail(format!("to {}", rel(repo, &root.to))),
            );
        }
    }
    for change in &plan.changes {
        out.push(
            Effect::path("move", rel(repo, &change.from)).detail(format!(
                "to {}, proposal.md becomes brief.md",
                rel(repo, &change.to)
            )),
        );
    }
    for rename in &plan.renames {
        out.push(
            Effect::path("rename", rel(repo, &rename.from))
                .detail(format!("to {}", rel(repo, &rename.to))),
        );
    }
    for brief in &plan.briefs {
        out.push(
            Effect::path("write", rel(repo, &brief.path))
                .detail(format!("pointer brief for {}", brief.source)),
        );
    }
    if let Some(gitkeep) = &plan.gitkeep {
        out.push(Effect::path("remove", rel(repo, gitkeep)));
    }
    if config_changes {
        let rewrite = Effect::path("rewrite", "canon.yaml");
        out.push(match storage_detail(storage) {
            Some(detail) => rewrite.detail(detail),
            None => rewrite,
        });
    }
    if plan.add_source {
        out.push(
            Effect::path("rewrite", "canon.yaml")
                .detail("add the plans source `{ dialect: openspec, root: . }`"),
        );
    }
    for line in &plan.comments {
        out.push(Effect::path("rewrite", "canon.yaml").detail(format!(
            "line {}: `{}` becomes `{}`",
            line.line,
            line.old.trim_start(),
            line.new.trim_start()
        )));
    }
    if !plan.gitignore.is_empty() {
        out.push(
            Effect::path("rewrite", ".gitignore")
                .detail(format!("add {}", plan.gitignore.join(", "))),
        );
    }
    if plan.lfs_attributes {
        out.push(
            Effect::path("write", ".canon/artifacts/.gitattributes")
                .detail("the git LFS filter line for the evidence blobs"),
        );
    }
    out.extend(plan.legacy.effects());
    out.extend(
        plan.changes
            .iter()
            .chain(&plan.renames)
            .map(|c| &c.change)
            .chain(plan.reimport.iter().map(|(change, _)| change))
            .map(|change| Effect::record("reimport", change.as_str())),
    );
    out.extend(ledger);
    if let Some(pins) = pins {
        for rewrite in &pins.rewrites {
            let effect = Effect::path(
                "rewrite",
                rewrite.from.clone().unwrap_or_else(|| rewrite.to.clone()),
            );
            out.push(match &rewrite.from {
                Some(from) if *from != rewrite.to => effect.detail(format!(
                    "{} pinned to its evidence, filed as {}",
                    rewrite.kind.as_str(),
                    rewrite.to
                )),
                _ => effect.detail(format!("{} pinned to its evidence", rewrite.kind.as_str())),
            });
        }
    }
    let mut backed_up = plan.legacy.backed_up();
    backed_up.extend(names.backed_up());
    if config_changes {
        backed_up.push("canon.yaml".to_string());
    }
    if (!plan.gitignore.is_empty() || progress.replaces_gitignore_line())
        && !backed_up.iter().any(|path| path == ".gitignore")
    {
        backed_up.push(".gitignore".to_string());
    }
    let copies = backed_up
        .iter()
        .filter(|path| fs::symlink_metadata(repo.join(path)).is_ok_and(|meta| meta.is_file()))
        .count();
    if copies > 0 {
        out.push(
            Effect::path(
                "write",
                format!("{}/", canon_model::paths::MIGRATE_BACKUP_DIR),
            )
            .detail(format!("copies of the {copies} file(s) it rewrites")),
        );
    }
    if index_changes {
        out.push(Effect::record("rebuild", "scenario index"));
    }
    out
}

/// What the storage step does to `canon.yaml`, as an effect's detail; `None` when it does nothing.
fn storage_detail(step: &migrate_storage::Step) -> Option<String> {
    if step.is_empty() {
        return None;
    }
    let removed = step
        .removed
        .iter()
        .map(|block| format!("{} ({})", block.key, block.lines()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(if step.writes_storage {
        format!("delete {removed}; write `storage:` (mode: local, attachments: git)")
    } else {
        format!("delete {removed}")
    })
}

/// Whether the index rebuild has anything to do: the plan moves a spec root or
/// a change (the rebuild then reads another corpus), or a full sync of the
/// repo as it is now would write a record or find the corpus unclean. A
/// repo that is migrated and indexed has nothing to rebuild.
fn index_changes(repo: &Path, plan: &Plan, names: &migrate_names::Plan) -> bool {
    names.renames()
        || !plan.roots.is_empty()
        || !plan.changes.is_empty()
        || !plan.renames.is_empty()
        || !plan.reimport.is_empty()
        || crate::inventory::preview_sync(repo, None).map_or(true, |outcome| {
            !outcome.is_clean() || outcome.total_written() > 0
        })
}

/// `canon migrate [--commit --plan-digest D]` (module doc). The bare run
/// prints the plan and its `planDigest` and writes nothing; `--commit` applies
/// exactly that plan. Exit `0` previewed, migrated or nothing to do, `1`
/// migrated but the index rebuild found the corpus unclean, `2` refused or
/// failed.
/// The options of a relayed commit (0.32): an agent recording the human's
/// answer to a plan that re-binds `Approved:` lines.
#[derive(Debug, Default)]
pub struct RelayArgs {
    pub via: Option<String>,
    pub actor: Option<String>,
    pub approver: Option<String>,
    pub note: Option<String>,
}

pub fn run(repo: &crate::cli::RepoArgs, mode: &Mode, relay_args: RelayArgs, json: bool) -> u8 {
    let mut log = crate::json_out::Log::new(json);
    let repo = resolve_repo_root(repo);
    let canon_yaml = repo.join("canon.yaml");
    let text = match canon_store::eio::read_to_string(&canon_yaml) {
        Ok(text) => text,
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return crate::read_cause::config_error(format!(
                "cannot read `{}`: {e}",
                canon_yaml.display()
            ))
            .emit("canon migrate", json);
        }
        Err(_) => {
            return crate::cli_error::refused("CONFIG_REQUIRED", format!("`{}` does not exist; run it in a repo canon manages (`canon init` sets one up)", canon_yaml.display())).hint(atip::Hint::text("run `canon init` in the repository root first")).emit("canon migrate", json);
        }
    };
    let git = in_git_work_tree(&repo);
    // 0.51 F9: the progress database's move is planned first. In remote mode it is the only step, and without the old file
    // there is nothing `canon migrate` does there.
    let remote = canon_store::storage::StorageConfig::from_yaml(&text)
        .is_ok_and(|config| config.is_remote());
    let progress = match migrate_progress::plan(&repo, remote) {
        Ok(progress) => progress,
        Err(e) => return e.emit("canon migrate", json),
    };
    if remote {
        return run_remote(&repo, &progress, mode, log, json);
    }
    // 0.46 `storage-local-mode`: the removed placement keys go and `storage:` is written; every later step reads that text.
    let step = match migrate_storage::plan(&text) {
        Ok(step) => step,
        Err(refusal) => return refusal.into_error().emit("canon migrate", json),
    };
    step.warn();
    // 0.30 `ledger-naming`: the old world is recorded and the renaming planned first; every other step reads the renamed ledger.
    let names = match migrate_names::plan(&repo) {
        Ok(names) => names,
        Err(e) => {
            return preview_refusal(
                e.clone(),
                "fix what the message names, then run `canon migrate` again",
            )
            .emit("canon migrate", json);
        }
    };
    let renamed_config = step.text.clone();
    let plan = match plan(&repo, &renamed_config) {
        // The progress step replaces the old `.gitignore` line; the scaffold step does not add the new one a second time.
        Ok(mut plan) => {
            if progress.replaces_gitignore_line() {
                plan.gitignore
                    .retain(|line| *line != canon_model::paths::PROGRESS_DB_GITIGNORE);
            }
            plan.comments = crate::scaffold_comments::rewrite(&text).1;
            plan
        }
        Err(refusal) => return refusal.emit("canon migrate", json),
    };
    let config = match render_config(
        &renamed_config,
        &plan,
        plan.roots.len(),
        plan.drop_source.is_some(),
    ) {
        Ok(config) => config,
        Err(e) => {
            return crate::cli_error::refused("CONFIG_INVALID", e.clone())
                .reason("CANON_YAML")
                .hint(atip::Hint::text(
                    "fix what the message names, then run `canon migrate` again",
                ))
                .emit("canon migrate", json);
        }
    };
    // The renamed ledger is judged in a scratch copy (the review pins, the chore reviews of the briefs).
    let world = match names
        .renames()
        .then(|| migrate_names::scratch(&repo, &renamed_config, &names))
        .transpose()
    {
        Ok(world) => world,
        Err(e) => {
            return preview_refusal(e, "check that the system temp directory is a directory and that the ledger's files are valid, then run `canon migrate` again; nothing was changed").emit("canon migrate", json);
        }
    };
    let view = world.as_ref().map_or(repo.as_path(), |w| w.path());
    // 0.31 `brief-format`: the briefs in the 0.30 format, and the approvals and review pins their rewrite re-binds.
    let real_ledger = canon_gate::GateCtx::from_repo(&repo).ledger_root;
    let ledger_prefix = real_ledger.strip_prefix(&repo).map_or_else(
        |_| PathBuf::from(canon_model::paths::LEDGER_DIR),
        Path::to_path_buf,
    );
    let view_ledger = world
        .as_ref()
        .map_or_else(|| real_ledger.clone(), |w| w.ledger_root().to_path_buf());
    let briefs = match migrate_briefs::plan(&repo, &view_ledger, &ledger_prefix) {
        Ok(briefs) => briefs,
        Err(e) => {
            return preview_refusal(
                e,
                "fix what the message names, then run `canon migrate` again",
            )
            .emit("canon migrate", json)
        }
    };
    if git {
        let mut moved_paths = plan.moved_paths.clone();
        moved_paths.extend(names.moved_paths().into_iter().map(PathBuf::from));
        moved_paths.extend(briefs.paths());
        if let Some(dirty) = uncommitted(&repo, &moved_paths) {
            return crate::cli_error::refused("MIGRATION_CONFLICT", format!("uncommitted changes under the paths it moves; commit or stash them, then run it again:\n{dirty}")).hint(atip::Hint::text("commit or stash the listed paths (`git status` shows them), then run `canon migrate` again")).emit("canon migrate", json);
        }
    }

    // 0.49 (단두대 #159): the records of the retired `session` and `event` kinds are deleted by a step of this run.
    let retired = match migrate_retired::plan(&repo, &real_ledger) {
        Ok(retired) => retired,
        Err(e) => {
            return preview_refusal(
                e,
                "fix what the message names, then run `canon migrate` again",
            )
            .emit("canon migrate", json)
        }
    };
    let index_changes = index_changes(&repo, &plan, &names);
    print_plan(
        &repo,
        &plan,
        &progress,
        &names,
        &step,
        &briefs,
        &retired,
        config != text,
        index_changes,
        &mut log,
    );
    // The read-only steps after the file moves: the compaction and the review pins. A repo that is renamed
    // first is judged in its renamed state: a scratch copy of the ledger holds the files under their new names.
    let ledger_lines = match crate::ledger::migrate_lines(view, true) {
        Ok(lines) => lines,
        Err(e) => return e.emit("canon migrate", json),
    };
    let ledger_effects = match crate::ledger::migrate_effects(view) {
        Ok(effects) => effects,
        Err(e) => return e.emit("canon migrate", json),
    };
    let old_world = names.old_evidence();
    let pins = migrate_pins::run_in(
        &repo,
        world.as_ref().map(migrate_names::Scratch::ledger_root),
        &old_world,
        false,
    );
    let mut listed = effects(
        &repo,
        &plan,
        &progress,
        &names,
        &step,
        config != text,
        ledger_effects,
        pins.as_ref().ok(),
        index_changes,
    );
    listed.extend(briefs.effects());
    listed.extend(retired.effects());
    // What the plan read: canon.yaml and every path it moves, rewrites, renames or removes, by content (the files and the
    // trees under the directories it moves).
    let mut reads = safety::Reads::new()
        .path(&repo, "canon.yaml")
        .effect_paths(&repo, &listed);
    if !retired.row_keys().is_empty() {
        reads = reads.set("retired-rows", retired.row_keys());
    }
    let safe_plan = match safety::Plan::new("migrate", listed, reads) {
        Ok(plan) => plan,
        Err(e) => return e.emit("canon migrate", json),
    };
    // A plan that re-binds an `Approved:` line or a review pin is the human's to commit.
    let mut relay = None;
    if matches!(mode, Mode::Commit(_)) && (briefs.rebinds() || relay_args.via.is_some()) {
        let human_call = safe_plan.commit_command();
        let relay_call = format!("{human_call} --approver <their name> --note \"<their own words>\" --relayed-via <the question tool> --actor <your actor id>");
        let call = crate::relay::Call {
            via: relay_args.via.as_deref(),
            actor: relay_args.actor.as_deref(),
            approver: relay_args.approver.as_deref(),
            note: relay_args.note.as_deref(),
        };
        match crate::relay::authorize("canon migrate", &human_call, &relay_call, &repo, call) {
            Ok(found) => {
                relay = found.map(|found| canon_model::ApprovalRelay {
                    approver: relay_args.approver.as_ref().map(|a| a.trim().to_string()),
                    answer: relay_args.note.as_ref().map(|n| n.trim().to_string()),
                    ..found
                });
            }
            Err(error) => return error.emit("canon migrate", json),
        }
    }
    let commit = match safe_plan.gate(mode) {
        Ok(commit) => commit,
        Err(e) => return e.emit("canon migrate", json),
    };
    if !commit {
        crate::legacy::warn_stale_guide(&repo);
        for line in ledger_lines {
            log.line(line);
        }
        match &pins {
            Ok(report) => {
                for line in report.lines(true) {
                    log.line(line);
                }
            }
            Err(e) => log.line(format!("canon migrate: could not check the reviews against their evidence ({e}); a run that applies the plan checks them again")),
        }
        log.line(safe_plan.commit_hint());
        let report = MigrateReport {
            steps: log.into_lines(),
            backup_dir: None,
            index_records_written: None,
            index: None,
            plan: safe_plan.preview(),
        };
        if json {
            crate::json_out::data_with_next(
                "migrate",
                &report,
                &safe_plan.next_step(
                    "the plan only lists what would change; applying it takes its planDigest",
                ),
            );
        }
        return 0;
    }
    let committed_plan = safe_plan.committed();

    // Every file the run rewrites or removes is copied first (D9), then the 0.27-era hooks, scripts and skill are rewritten.
    let mut backed_up = plan.legacy.backed_up();
    backed_up.extend(names.backed_up());
    if config != text {
        backed_up.push("canon.yaml".to_string());
    }
    if (!plan.gitignore.is_empty() || progress.replaces_gitignore_line())
        && !backed_up.iter().any(|path| path == ".gitignore")
    {
        backed_up.push(".gitignore".to_string());
    }
    // The backup directory, canon.yaml and .gitignore are what the run writes first: refused before any copy is made.
    let (backup_root, yaml_path, gitignore_path) = (
        repo.join(canon_model::paths::MIGRATE_BACKUP_DIR),
        repo.join("canon.yaml"),
        repo.join(".gitignore"),
    );
    let retired_targets = retired.targets(&repo);
    let progress_targets = progress.targets(&repo);
    let mut writes: Vec<&Path> = vec![&backup_root];
    writes.extend(retired_targets.iter().map(PathBuf::as_path));
    writes.extend(progress_targets.iter().map(PathBuf::as_path));
    if config != text {
        writes.push(&yaml_path);
    }
    if !plan.gitignore.is_empty() {
        writes.push(&gitignore_path);
    }
    if let Some(code) = crate::write_mode::refuse_unwritable(&writes, "canon migrate", json) {
        return code;
    }
    // The progress database is taken for the move before anything is written: another connection holding it open refuses the
    // run here (`STORAGE_UNAVAILABLE`), with nothing moved or copied.
    let original = match progress.original(&repo) {
        Ok(original) => original,
        Err(e) => return e.emit("canon migrate", json),
    };
    if let Err(e) = progress.take(&repo) {
        return e.emit("canon migrate", json);
    }
    let backup_path = match crate::legacy::backup(&repo, &backed_up) {
        Ok(dir) => dir,
        Err(e) => return crate::cli_error::refused(
            "WRITE_FAILED",
            format!("{e}; nothing was rewritten"),
        )
        .hint(atip::Hint::text(
            "check that .canon/ is writable and the disk has room, then run `canon migrate` again",
        ))
        .emit("canon migrate", json),
    };
    // Everything a step may touch is copied once more, whole, so `canon migrate-revert` can undo every step; a
    // repeat that only rebuilds the index leaves no snapshot (the newest one stays the one to revert).
    let snapshotted = safe_plan
        .effects()
        .iter()
        .any(|effect| effect.action != "rebuild");
    let resume = migrate_briefs::resume_backup(&repo);
    let backup_path = if resume.is_some() {
        resume.clone()
    } else if names.renames() || snapshotted {
        match migrate_names::backup_dir(&repo, backup_path) {
            Ok(dir) => Some(dir),
            Err(e) => return crate::cli_error::refused("WRITE_FAILED", format!("{e}; nothing was rewritten")).hint(atip::Hint::text("check that .canon/ is writable and the disk has room, then run `canon migrate` again")).emit("canon migrate", json),
        }
    } else {
        backup_path
    };
    if let Some(dir) = backup_path
        .as_ref()
        .filter(|_| snapshotted && resume.is_none())
    {
        let extra = snapshot_paths(&plan, &names);
        if let Err(e) = migrate_names::snapshot(&repo, dir, &migrate_names::scope(&repo, extra)) {
            return crate::cli_error::refused("WRITE_FAILED", format!("{e}; nothing was rewritten")).hint(atip::Hint::text("check that .canon/ is writable and the disk has room, then run `canon migrate` again")).emit("canon migrate", json);
        }
        let rekeyed = names.sqlite.as_ref().map_or(0, |rows| rows.rekeys.len());
        if let Err(e) = migrate_progress::backup(
            &repo,
            dir,
            &progress,
            original.as_ref(),
            retired.row_keys().len(),
            rekeyed,
        ) {
            return crate::cli_error::refused("WRITE_FAILED", format!("{e}; nothing was rewritten")).hint(atip::Hint::text("check that .canon/ is writable and the disk has room, then run `canon migrate` again")).emit("canon migrate", json);
        }
    }
    let backup_dir = backup_path.as_ref().map(|dir| {
        log.line(format!(
            "canon migrate: backed up {} file(s) it rewrites under {}/",
            backed_up.len(),
            canon_model::paths::MIGRATE_BACKUP_DIR
        ));
        rel(&repo, dir)
    });
    // The progress database moves before every other step: the steps after it write `.canon/progress.db`.
    if let Err(e) = progress.apply(&repo) {
        return e.emit("canon migrate", json);
    }
    if let Some(line) = progress.done_line() {
        log.line(line);
    }
    // The renaming comes before every other step after it; one that fails reverts itself.
    if let Some(dir) = backup_path.as_ref().filter(|_| names.renames()) {
        if let Err(e) = migrate_names::apply(&repo, &names, dir, git) {
            return stopped("STOPPED", e, "fix what the message names, then run `canon migrate` again; the originals are in .canon/migrate-backup/").emit("canon migrate", json);
        }
        log.line(format!("canon migrate: renamed {} record file(s) to the 0.30 rule (kind=<kind>/<components>_<digest8>.json)", names.moves.len()));
    }
    if let Some(dir) = backup_path.as_ref() {
        if let Err(e) = migrate_briefs::apply(&repo, &briefs, dir, relay.as_ref()) {
            return stopped("STOPPED", format!("{e}; running `canon migrate` again finishes the rest"), "fix what the message names, then run `canon migrate` again; the originals are in .canon/migrate-backup/")
                .emit("canon migrate", json);
        }
        if briefs.writes() {
            log.line(format!(
                "canon migrate: rewrote {} brief(s) to the 0.31 format{}",
                briefs.briefs.len(),
                if briefs.rebinds() {
                    format!(
                        " and re-bound {} `Approved:` line(s) and {} review pin(s)",
                        briefs
                            .briefs
                            .iter()
                            .filter(|b| b.rebinds_approval())
                            .count(),
                        briefs.reviews.len()
                    )
                } else {
                    String::new()
                }
            ));
        }
    }
    if let Err(e) = plan.legacy.apply(&repo) {
        return stopped("STOPPED", format!("{e}; running `canon migrate` again finishes the rest"), "fix what the message names, then run `canon migrate` again; the originals are in .canon/migrate-backup/").emit("canon migrate", json);
    }
    for effect in plan.legacy.effects() {
        log.line(format!("canon migrate:{}", safety::effect_line(&effect)));
    }
    for note in plan.legacy.notes() {
        log.line(format!("canon migrate: {note}"));
    }

    if !retired.is_empty() {
        if let Err(e) = retired.apply(&repo) {
            return stopped("STOPPED", format!("{e}; running `canon migrate` again finishes the rest, and `canon migrate-revert` restores what this run deleted"), "fix what the message names, then run `canon migrate` again; the originals are in .canon/migrate-backup/").emit("canon migrate", json);
        }
        log.line(retired.done_line());
    }
    let applied = apply(&repo, &plan, git, &mut log);
    // The openspec source goes only once every change moved and every
    // pointer brief is written: a rerun reads the approvals still there.
    let drop_source = applied.error.is_none() && applied.briefs_done;
    let written = render_config(&renamed_config, &plan, applied.roots, drop_source)
        .map_err(|e| format!("could not rewrite canon.yaml: {e}"))
        .and_then(|config| {
            if config == text {
                Ok(())
            } else {
                canon_store::write_atomic(&canon_yaml, config.as_bytes())
                    .map_err(|e| format!("failed to write {}: {e}", canon_yaml.display()))
            }
        });
    if let Err(e) = written {
        return stopped("STOPPED", format!("{e}; canon.yaml is unchanged, and running `canon migrate` again finishes what this run started"), "fix what the message names, then run `canon migrate` again; canon.yaml is unchanged").emit("canon migrate", json);
    }
    if config != text && applied.error.is_none() {
        log.line("canon migrate: rewrote canon.yaml");
    }
    if let Some(e) = applied.error {
        return stopped("STOPPED", format!("{e}; what moved is recorded in canon.yaml, so running `canon migrate` again finishes the rest"), "run `canon migrate` again; it finishes the rest").emit("canon migrate", json);
    }
    // Only now that canon.yaml no longer lists the openspec source do its
    // placeholder and emptied directories go: removed earlier, a stopped
    // run would leave a configured source whose `openspec/changes/` is
    // gone, which the openspec reader then reads as the repo root.
    if drop_source && plan.drop_source.is_some() {
        if let Err(e) = remove_dropped_source(&repo, &plan, git, &mut log) {
            return stopped(
                "STOPPED",
                format!("{e}; canon.yaml no longer lists the source, so remove it by hand"),
                "remove the source from canon.yaml by hand, then run `canon migrate` again",
            )
            .emit("canon migrate", json);
        }
    }

    let moved = plan.changes.iter().chain(&plan.renames).map(|c| {
        (
            &c.change,
            if c.to.ends_with("brief.md") {
                c.to.parent().unwrap_or(&c.to)
            } else {
                c.to.as_path()
            },
        )
    });
    for (change, dir) in moved.chain(
        plan.reimport
            .iter()
            .map(|(change, dir)| (change, dir.as_path())),
    ) {
        match crate::plans::refresh_change(&repo, change) {
            Ok(_) => log.line(format!("canon migrate: re-imported change `{}` from {} (same change id; its tasks and adoption keep joining)", change.as_str(), rel(&repo, dir))),
            Err(e) => {
                return stopped("STOPPED", format!("moved change `{}` but could not re-import it: {e}; run `canon migrate` again", change.as_str()), "run `canon migrate` again; it re-imports the moved change").emit("canon migrate", json);
            }
        }
    }
    // the progress database's line is replaced in place before the lines the repository lacks are added
    if let Err(e) = progress.apply_gitignore(&repo) {
        return e.emit("canon migrate", json);
    }
    match crate::init::scaffold_gitignore(&repo) {
        Ok(added) if !added.is_empty() => log.line(format!(
            "canon migrate: added to .gitignore: {}",
            added.join(", ")
        )),
        Ok(_) => {}
        Err(e) => {
            return crate::cli_error::refused(
                "WRITE_FAILED",
                format!("failed to update .gitignore: {e}"),
            )
            .hint(atip::Hint::text(
                "check that the path is writable and the disk has room, then run the command again",
            ))
            .emit("canon migrate", json);
        }
    }
    if plan.lfs_attributes {
        match canon_gate::artifact_store::ensure_lfs_attributes(&repo) {
            Ok(true) => log.line(
                "canon migrate: wrote .canon/artifacts/.gitattributes (the git LFS filter line)",
            ),
            Ok(false) => {}
            Err(e) => {
                return stopped(
                    "STOPPED",
                    format!("failed to write .canon/artifacts/.gitattributes: {e}"),
                    "check that .canon/artifacts is writable, then run `canon migrate` again",
                )
                .emit("canon migrate", json)
            }
        }
    }
    if git {
        let tracked = tracked_index_files(&repo);
        if tracked > 0 {
            log.line(format!(
                "canon migrate: note — {tracked} scenario index file(s) under {} are tracked in git; the index is derived and now ignored, so `git rm -r --cached {}` stops tracking them",
                paths::SCENARIO_INDEX_GITIGNORE,
                paths::SCENARIO_INDEX_GITIGNORE
            ));
        }
    }
    match crate::ledger::migrate_lines(&repo, false) {
        Ok(lines) => {
            for line in lines {
                log.line(line);
            }
        }
        Err(e) => {
            return stopped("STOPPED", format!("{}; what moved is in the archive, so running `canon migrate` again finishes the rest", e.message()), "run `canon ledger compact` (or `canon migrate`) again; it finishes the rest")
                .emit("canon migrate", json);
        }
    }
    // A run that wrote something, or that finished a stopped one in its backup (whose plan may have nothing left but
    // the index), seals the backup.
    rebuild_index(
        &repo,
        log,
        committed_plan,
        backup_dir,
        snapshotted || resume.is_some(),
        &old_world,
        json,
    )
}

/// `canon migrate` in remote mode (0.51 F3, F9): the records are commits of the records repository, so the only step is
/// the move of the progress database, which is a file of the work folder and never a record. Without the old file there is
/// nothing it does there (`REMOTE_OPERATION_UNSUPPORTED`). No snapshot is taken and no `.gitignore` is touched.
fn run_remote(
    repo: &Path,
    progress: &migrate_progress::Step,
    mode: &Mode,
    mut log: crate::json_out::Log,
    json: bool,
) -> u8 {
    if progress.is_empty() {
        return crate::cli_error::refused("REMOTE_OPERATION_UNSUPPORTED", "`canon migrate` rewrites `.canon/` as a whole, and in remote mode the records are commits of the records repository; the progress database has its 0.51 name already, so there is nothing to do here")
            .hint(atip::Hint::text("nothing to do: the records repository is migrated by the canon that writes it"))
            .emit("canon migrate", json);
    }
    for line in progress.lines() {
        log.line(line);
    }
    let listed = progress.effects();
    let reads = safety::Reads::new()
        .path(repo, "canon.yaml")
        .effect_paths(repo, &listed);
    let safe_plan = match safety::Plan::new("migrate", listed, reads) {
        Ok(plan) => plan,
        Err(e) => return e.emit("canon migrate", json),
    };
    let commit = match safe_plan.gate(mode) {
        Ok(commit) => commit,
        Err(e) => return e.emit("canon migrate", json),
    };
    if !commit {
        log.line(safe_plan.commit_hint());
        let report = MigrateReport {
            steps: log.into_lines(),
            backup_dir: None,
            index_records_written: None,
            index: None,
            plan: safe_plan.preview(),
        };
        if json {
            crate::json_out::data_with_next(
                "migrate",
                &report,
                &safe_plan.next_step(
                    "the plan only lists what would change; applying it takes its planDigest",
                ),
            );
        }
        return 0;
    }
    let committed = safe_plan.committed();
    if let Err(e) = progress.apply(repo) {
        return e.emit("canon migrate", json);
    }
    if let Some(line) = progress.done_line() {
        log.line(line);
    }
    if json {
        crate::json_out::data(
            "migrate",
            &MigrateReport {
                steps: log.into_lines(),
                backup_dir: None,
                index_records_written: None,
                index: None,
                plan: committed,
            },
        );
    }
    0
}

/// The plan for `repo` with `canon.yaml` `text`, or its refusal: `SKILLS_TARGET_INVALID` when the skill stub it installs again
/// meets a link canon does not write through (0.52 #181), else the preview's refusal of what the message names.
fn plan(repo: &Path, text: &str) -> Result<Plan, CliError> {
    let refuse = |message: String| {
        preview_refusal(
            message,
            "fix what the message names, then run `canon migrate` again",
        )
    };
    let doc: Value = serde_yaml::from_str(text)
        .map_err(|e| refuse(format!("canon.yaml is not valid YAML: {e}")))?;
    let mut plan = Plan::default();
    plan_roots(repo, &doc, &mut plan).map_err(refuse)?;
    plan_changes(repo, &doc, &mut plan).map_err(refuse)?;
    let selection = skills::select_providers(repo, None).map_err(|e| refuse(e.to_string()))?;
    if selection.origin == ProviderOrigin::Lock {
        plan.providers = Some(selection.providers);
    }
    plan.gitignore = crate::init::missing_gitignore_lines(repo)
        .into_iter()
        .map(|(_, line)| line)
        .collect();
    plan.legacy = crate::legacy::plan(repo).map_err(|e| match &e {
        crate::legacy::LegacyError::PlanStub(cause)
            if crate::run::skills::skills_error(cause).code() == "SKILLS_TARGET_INVALID" =>
        {
            crate::run::skills::skills_error(cause)
        }
        _ => refuse(e.to_string()),
    })?;
    plan.lfs_attributes = canon_store::storage::StorageConfig::from_yaml(text)
        .is_ok_and(|storage| storage.attachments == canon_store::storage::Attachments::Lfs)
        && !canon_gate::artifact_store::has_lfs_attributes(repo).unwrap_or(false);
    Ok(plan)
}

/// `path` relative to `repo`, `/`-separated, without `./` or a trailing
/// `/`; `None` when it leaves the repo.
fn normalized(repo: &Path, path: &Path) -> Option<String> {
    let path = if path.is_absolute() {
        path.strip_prefix(repo).ok()?
    } else {
        path
    };
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?.to_string()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

/// [`RootMove`]s for every configured spec root (module doc).
fn plan_roots(repo: &Path, doc: &Value, plan: &mut Plan) -> Result<(), String> {
    // `(entry index, id, root as written)`; `None` index: no `specs:` key.
    let mut entries: Vec<(Option<usize>, String, Option<String>)> = Vec::new();
    match doc.get("specs") {
        None => entries.push((None, "root".to_string(), None)),
        Some(specs) => {
            let roots = specs
                .get("roots")
                .and_then(Value::as_sequence)
                .ok_or("canon.yaml `specs:` has no `roots:` list")?;
            for (index, entry) in roots.iter().enumerate() {
                let id = entry
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or("a canon.yaml `specs.roots[]` entry has no `id`")?;
                let root = entry
                    .get("root")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                entries.push((Some(index), id.to_string(), root));
            }
        }
    }
    for (index, id, written) in entries {
        // What 0.16 resolved this entry to.
        let old = written
            .clone()
            .unwrap_or_else(|| OLD_DEFAULT_ROOT.to_string());
        let old_path = repo.join(&old);
        let Some(old_rel) = normalized(repo, &old_path) else {
            continue;
        };
        let moves_home = old_rel == OLD_DEFAULT_ROOT;
        let new_rel = if moves_home {
            paths::SPECS_DIR.to_string()
        } else {
            old_rel.clone()
        };
        let new_path = repo.join(&new_rel);
        let nested = old_path.join("features").join("kind=feature");
        let to = new_path.join("kind=feature");
        let flat = old_path.join("kind=feature");
        let from = if nested.is_dir() {
            nested
        } else if moves_home && flat.is_dir() {
            flat
        } else {
            // Nothing left to move. The files are at `to` and the entry
            // still names `specs` explicitly: an earlier run moved them and
            // stopped before writing canon.yaml, so only that edit is left.
            // (An entry without `root:` already resolves to `.canon/specs`.)
            if let (true, true, Some(index)) = (moves_home && written.is_some(), to.is_dir(), index)
            {
                let config = Some(RootConfigEdit::Entry {
                    index,
                    new_root: new_rel.clone(),
                    former: old_rel.clone(),
                    explicit_root: true,
                });
                plan.roots.push(RootMove {
                    id,
                    from: None,
                    to,
                    config,
                    emptied: vec![old_path.join("features"), old_path.clone()],
                });
            }
            continue;
        };
        if fs::canonicalize(&from)
            .ok()
            .zip(fs::canonicalize(&to).ok())
            .is_some_and(|(from, to)| from == to)
        {
            continue;
        }
        if to.exists() {
            return Err(format!(
                "spec root `{id}`: {} would move to {}, which already exists; move what is there out of the way first",
                rel(repo, &from),
                rel(repo, &to)
            ));
        }
        let config = if !moves_home {
            None
        } else {
            match (index, written.is_some()) {
                (Some(index), explicit_root) => Some(RootConfigEdit::Entry {
                    index,
                    new_root: new_rel.clone(),
                    former: old_rel.clone(),
                    explicit_root,
                }),
                (None, _) => Some(RootConfigEdit::Section {
                    new_root: new_rel.clone(),
                    former: old_rel.clone(),
                }),
            }
        };
        let mut emptied = Vec::new();
        if from.parent() != Some(old_path.as_path()) {
            emptied.push(old_path.join("features"));
        }
        if moves_home {
            emptied.push(old_path.clone());
        }
        plan.moved_paths.push(from.clone());
        plan.roots.push(RootMove {
            id,
            from: Some(from),
            to,
            config,
            emptied,
        });
    }
    Ok(())
}

/// The plan sources `canon.yaml` lists, as `(dialect, root)` written.
fn plan_sources(doc: &Value) -> Vec<(String, String)> {
    doc.get("plans")
        .and_then(|plans| plans.get("sources"))
        .and_then(Value::as_sequence)
        .map_or_default(|sources| {
            sources
                .iter()
                .map(|source| {
                    let text = |key: &str| {
                        source
                            .get(key)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string()
                    };
                    (text("dialect"), text("root"))
                })
                .collect()
        })
}

/// The openspec reader's diagnostics that mean a whole change directory
/// went unread (as opposed to one task row of a change that was read).
const UNREAD_DIR_REASONS: [&str; 3] = [
    "missing-proposal-md",
    "invalid-change-id-grammar",
    "unreadable-directory",
];

/// [`ChangeMove`]s, [`PointerBrief`]s, what an interrupted run left
/// unfinished, and the openspec source to drop (module doc).
fn plan_changes(repo: &Path, doc: &Value, plan: &mut Plan) -> Result<(), String> {
    // A `canon.yaml` with no `plans:` key: migrate alone still reads the repository's `openspec/changes/` as 0.51 did, the one
    // command that knows the old layout, to move what canon wrote and to name what stays. Only that directory: the reader
    // takes a root without it as a changes directory itself, and every directory of the repository would read as material.
    let mut sources = crate::plans::load_plan_sources_from_config(&repo.join("canon.yaml"), repo)
        .map_err(|e| e.to_string())?;
    let no_plans_key = doc.get("plans").is_none();
    if no_plans_key && repo.join("openspec/changes").is_dir() {
        sources.push(crate::plans::PlanSource {
            dialect: "openspec".to_string(),
            root: repo.to_path_buf(),
        });
    }
    let Some(entry) = find_plan_adapter("openspec") else {
        return Ok(());
    };
    let versions = change_versions(repo);
    let canon_changes = repo.join(paths::CHANGES_DIR);
    plan_unfinished(repo, &canon_changes, &versions, plan)?;
    // Per openspec source root, repo-relative: how much change material
    // stays under it, read or not.
    let mut staying: BTreeMap<String, usize> = BTreeMap::new();
    let mut external = Vec::new();
    for source in sources
        .iter()
        .filter(|source| source.dialect() == "openspec")
    {
        let root = source.root().to_path_buf();
        let root_rel = normalized(repo, &root).unwrap_or_default();
        let staying = staying.entry(root_rel.clone()).or_default();
        let outcome = entry.adapter.parse(&PlanSourceHandle::Path(root.clone()));
        for malformed in outcome
            .malformed
            .iter()
            .filter(|m| UNREAD_DIR_REASONS.contains(&m.reason.as_str()))
        {
            *staying += 1;
            let path = if root_rel.is_empty() {
                malformed.path.clone()
            } else {
                format!("{root_rel}/{}", malformed.path)
            };
            let hint = malformed
                .hint
                .as_deref()
                .map_or_default(|hint| format!("; {hint}"));
            plan.left.push(format!(
                "{path} stays where it is: the openspec reader cannot read it ({}{hint})",
                malformed.reason
            ));
        }
        for change in outcome.changes {
            let id = change.change_id.as_str().to_string();
            let Some(proposal) = proposal_path(&root, &change.change_id) else {
                *staying += 1;
                plan.left.push(format!(
                    "change `{id}` stays where it is: its proposal.md was not found under {}",
                    if root_rel.is_empty() { "." } else { &root_rel }
                ));
                continue;
            };
            let Some(dir) = proposal.parent().map(Path::to_path_buf) else {
                continue;
            };
            let archived = dir
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "archive");
            match canon_written(&dir, versions.get(&id).map(|v| v.first_adopted)) {
                Ok(()) => {
                    let to = if archived {
                        canon_changes.join("archive").join(&id)
                    } else {
                        canon_changes.join(&id)
                    };
                    if to.exists() {
                        return Err(format!(
                            "change `{id}`: {} would move to {}, which already exists",
                            rel(repo, &dir),
                            rel(repo, &to)
                        ));
                    }
                    preflight_change(repo, &dir)?;
                    plan.moved_paths.push(dir.clone());
                    plan.changes.push(ChangeMove {
                        change: change.change_id.clone(),
                        from: dir,
                        to,
                    });
                }
                Err(why) => {
                    *staying += 1;
                    if let Some(why) = why {
                        plan.left
                            .push(format!("{} stays where it is: {why}", rel(repo, &dir)));
                    } else {
                        external.push(id.clone());
                    }
                    let text = fs::read_to_string(&proposal).unwrap_or_default();
                    if let Some(approval) = field(&text, "Approved:") {
                        let brief = canon_changes.join(&id).join("brief.md");
                        let recorded = fs::read_to_string(&brief)
                            .ok()
                            .is_some_and(|brief| field(&brief, "Approved:").is_some());
                        if recorded {
                            continue;
                        }
                        if canon_changes.join(&id).exists() {
                            return Err(format!(
                                "change `{id}`: its approval in {} would be copied to {}, but {} already exists without an `Approved:` line; record the approval there by hand",
                                rel(repo, &proposal),
                                rel(repo, &brief),
                                rel(repo, &canon_changes.join(&id))
                            ));
                        }
                        plan.briefs.push(PointerBrief {
                            path: brief,
                            source: rel(repo, &proposal),
                            approval: approval.to_string(),
                        });
                    }
                }
            }
        }
    }
    if !external.is_empty() {
        plan.left.push(format!("{} openspec change(s) not written by `canon changes create` stay where they are, read as an external plan: {}", external.len(), external.join(", ")));
    }
    // The 0.16 init's `{ dialect: openspec, root: . }`, once nothing is
    // left under it: no change that stays, and no file or directory in
    // `openspec/changes/` this run does not move.
    for (index, (dialect, root)) in plan_sources(doc).into_iter().enumerate() {
        if dialect != "openspec" || normalized(repo, Path::new(&root)).as_deref() != Some("") {
            continue;
        }
        if staying.get("").copied().unwrap_or_default() > 0 {
            break;
        }
        let unread = unread_material(repo, plan);
        if !unread.is_empty() {
            plan.left.push(format!(
                "the plans source `{{ dialect: openspec, root: . }}` stays: canon has not read {}",
                unread.join(", ")
            ));
            break;
        }
        plan.drop_source = Some(index);
        let gitkeep = repo.join("openspec/changes/.gitkeep");
        if gitkeep.is_file() {
            plan.gitkeep = Some(gitkeep);
        }
        break;
    }
    // No `plans:` key, and change material that this run does not move stays under `openspec/changes/` (archive included):
    // the source that keeps reading it. A file that is no change is not counted.
    plan.add_source = no_plans_key && staying.get("").copied().unwrap_or_default() > 0;
    Ok(())
}

/// Every entry of `openspec/changes/` (and of its `archive/`) that is
/// neither init's `.gitkeep` nor a change this run moves, repo-relative.
fn unread_material(repo: &Path, plan: &Plan) -> Vec<String> {
    let moved = |path: &Path| plan.changes.iter().any(|change| change.from == path);
    let mut unread = Vec::new();
    let changes = repo.join("openspec/changes");
    for entry in fs::read_dir(&changes)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if entry.file_name() == ".gitkeep" || moved(&path) {
            continue;
        }
        if entry.file_name() == "archive" && path.is_dir() {
            unread.extend(
                fs::read_dir(&path)
                    .into_iter()
                    .flatten()
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| !moved(p))
                    .map(|p| rel(repo, &p)),
            );
            continue;
        }
        unread.push(rel(repo, &path));
    }
    unread.sort();
    unread
}

/// Refuse a change move that could stop halfway: both files must be there,
/// no `brief.md` may be in the way, and the directory and its parent must
/// be writable (the directory is moved, then `proposal.md` renamed in it).
fn preflight_change(repo: &Path, dir: &Path) -> Result<(), String> {
    let shown = rel(repo, dir);
    for name in ["proposal.md", "tasks.md"] {
        if !dir.join(name).is_file() {
            return Err(format!("change dir {shown} has no {name}"));
        }
    }
    if dir.join("brief.md").exists() {
        return Err(format!("change dir {shown} already holds a brief.md, so its proposal.md cannot be renamed to it"));
    }
    for path in [dir, dir.parent().unwrap_or(repo)] {
        if fs::metadata(path).map_or(true, |meta| meta.permissions().readonly()) {
            return Err(format!(
                "{} is not writable, so change dir {shown} cannot be moved",
                rel(repo, path)
            ));
        }
    }
    Ok(())
}

/// What an interrupted run left in `.canon/changes/` ([`Plan::renames`],
/// [`Plan::reimport`]). A pointer brief (`Source:`) is not a change.
fn plan_unfinished(
    repo: &Path,
    canon_changes: &Path,
    versions: &BTreeMap<String, ChangeVersions>,
    plan: &mut Plan,
) -> Result<(), String> {
    let subdirs = |dir: &Path| -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        dirs
    };
    let dirs = subdirs(canon_changes)
        .into_iter()
        .filter(|dir| !dir.ends_with("archive"))
        .chain(subdirs(&canon_changes.join("archive")));
    for dir in dirs {
        let Some(change) = dir
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| ChangeId::parse(name).ok())
        else {
            continue;
        };
        let (proposal, brief) = (dir.join("proposal.md"), dir.join("brief.md"));
        if proposal.is_file() {
            if brief.exists() {
                return Err(format!("{} holds both proposal.md and brief.md; keep one as brief.md (the file canon reads), then run it again", rel(repo, &dir)));
            }
            plan.renames.push(ChangeMove {
                change,
                from: proposal,
                to: brief,
            });
            continue;
        }
        let pointer = fs::read_to_string(&brief)
            .ok()
            .is_some_and(|text| field(&text, "Source:").is_some());
        if brief.is_file()
            && !pointer
            && versions
                .get(change.as_str())
                .is_some_and(|v| v.latest_actor == "canon-plan-import-openspec")
        {
            plan.reimport.push((change, dir));
        }
    }
    Ok(())
}

/// What the ledger says about one change id ([`change_versions`]).
struct ChangeVersions {
    /// Whether its first stored version already names a subject.
    first_adopted: bool,
    /// The actor of its latest stored version.
    latest_actor: String,
}

/// [`ChangeVersions`] of every stored change, by change id. A change tier
/// this run cannot read gives none, so no change counts as canon-written.
fn change_versions(repo: &Path) -> BTreeMap<String, ChangeVersions> {
    let ledger =
        canon_store::git_tier::GitTier::new(canon_gate::GateCtx::from_repo(repo).ledger_root);
    let Ok(mut result) =
        canon_store::tier::Tier::read(&ledger, &TierQuery::kind(RecordKind::Change))
    else {
        return BTreeMap::new();
    };
    // "First stored version" is a history read: archived versions count (0.23 D2).
    if let Some(archive) = ledger.archive_tier() {
        if let Ok(archived) =
            canon_store::tier::Tier::read(&archive, &TierQuery::kind(RecordKind::Change))
        {
            result.records.extend(archived.records);
        }
    }
    type At = chrono::DateTime<chrono::Utc>;
    type Newest = ((At, bool), (At, String));
    let mut seen: BTreeMap<String, Newest> = BTreeMap::new();
    for raw in result.records {
        let Some(id) = raw.0.get("change_id").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(at) = raw
            .0
            .get("at")
            .and_then(serde_json::Value::as_str)
            .and_then(|at| at.parse::<At>().ok())
        else {
            continue;
        };
        let adopted = serde_json::from_value::<canon_model::Change>(raw.0.clone())
            .is_ok_and(|change| !change.subject_ids.is_empty());
        let actor = raw
            .0
            .get("actor")
            .and_then(|a| a.get("agent_id"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let slot = seen
            .entry(id.to_string())
            .or_insert(((at, adopted), (at, actor.clone())));
        if at < slot.0 .0 {
            slot.0 = (at, adopted);
        }
        if at >= slot.1 .0 {
            slot.1 = (at, actor);
        }
    }
    seen.into_iter()
        .map(|(id, ((_, first_adopted), (_, latest_actor)))| {
            (
                id,
                ChangeVersions {
                    first_adopted,
                    latest_actor,
                },
            )
        })
        .collect()
}

/// `Ok` when the change dir `dir` was written by `canon changes create`
/// (0.14–0.16), which takes both signals: its files still open with that
/// command's scaffold (`proposal.md` through the `## What Changes`
/// comment, `tasks.md` through the row-grammar comment; what follows is
/// free), and the change's first stored version is already adopted
/// (`adopted`), because `changes create` adopts before any ingest. `Err(None)`
/// when neither holds (an external change); `Err(Some(why))` when only
/// one does, or the change has no stored version, naming why it stays.
fn canon_written(dir: &Path, adopted: Option<bool>) -> Result<(), Option<String>> {
    let read = |name: &str| {
        fs::read_to_string(dir.join(name)).map_or_default(|text| text.replace("\r\n", "\n"))
    };
    let proposal = read("proposal.md");
    let tasks = read("tasks.md");
    let title = proposal
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .unwrap_or_default();
    let scaffold = !title.is_empty()
        && proposal.starts_with(&scaffold_proposal(title))
        && tasks.starts_with(&scaffold_tasks(title));
    match (scaffold, adopted) {
        (true, Some(true)) => Ok(()),
        (false, None | Some(false)) => Err(None),
        (true, None) => Err(Some("its files are `canon changes create`'s scaffold, but canon has no stored record of the change to confirm it".to_string())),
        (true, Some(false)) => Err(Some("its files are `canon changes create`'s scaffold, but its first stored version was not adopted into a subject, as `canon changes create` adopts".to_string())),
        (false, Some(true)) => Err(Some("its first stored version was adopted at once, as `canon changes create` adopts, but its files are not that command's scaffold".to_string())),
    }
}

/// `text` with the plan's `canon.yaml` edits: the first `roots_done`
/// root moves', the openspec source removal when `drop_source`, the
/// openspec source an absent `plans:` key needs, `skills.providers`, and
/// last the scaffold comment lines. Each edit checks its own result; the
/// comment lines change no value of the file, read once more.
fn render_config(
    text: &str,
    plan: &Plan,
    roots_done: usize,
    drop_source: bool,
) -> Result<String, String> {
    let mut out = text.to_string();
    for root in plan.roots.iter().take(roots_done) {
        if let Some(edit) = &root.config {
            out = edit_spec_root(&out, edit)?;
        }
    }
    if drop_source {
        if let Some(index) = plan.drop_source {
            out = drop_plan_source(&out, index)?;
        }
    }
    if plan.add_source {
        out = add_plan_source(&out)?;
    }
    if let Some(providers) = &plan.providers {
        out = skills::rewrite_skills_section(&out, providers).map_err(|e| e.to_string())?;
    }
    let (commented, lines) = crate::scaffold_comments::rewrite(&out);
    if !lines.is_empty() {
        let value = |text: &str| serde_yaml::from_str::<Value>(text).ok();
        if value(&commented).is_none() || value(&commented) != value(&out) {
            return Err("bringing the scaffold comment lines up to date would change a value of canon.yaml (a line that reads as one of them stands inside a value); change those lines by hand".to_string());
        }
        out = commented;
    }
    Ok(out)
}

/// The file's newline: `\r\n` when it uses it, else `\n`.
fn newline_of(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

/// The line span `[start, end)` of the top-level `key:` section: the key
/// line and the indented lines after it (a blank line belongs to it only
/// when an indented line follows), as `canon skills-install` reads
/// `skills:`.
fn section(lines: &[&str], key: &str) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| {
        line.strip_prefix(key)
            .is_some_and(|rest| rest.starts_with(':'))
    })?;
    let mut end = start + 1;
    let mut cursor = start + 1;
    while let Some(line) = lines.get(cursor) {
        if line.trim().is_empty() {
            cursor += 1;
        } else if line.starts_with(' ') || line.starts_with('\t') {
            cursor += 1;
            end = cursor;
        } else {
            break;
        }
    }
    Some((start, end))
}

/// The list items of the section span `[start, end)`: the line index each
/// one starts at, at the indent of the first `- ` line after `list_key:`.
fn list_items(lines: &[&str], (start, end): (usize, usize), list_key: &str) -> Vec<usize> {
    let Some(key_line) = (start..end).find(|&i| {
        lines[i]
            .trim_start()
            .strip_prefix(list_key)
            .is_some_and(|rest| rest.starts_with(':'))
    }) else {
        return Vec::new();
    };
    let key_indent = indent(lines[key_line]);
    let mut items = Vec::new();
    let mut item_indent = None;
    for (i, line) in lines.iter().enumerate().take(end).skip(key_line + 1) {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let at = indent(line);
        if at <= key_indent && !(at == key_indent && trimmed.starts_with("- ")) {
            break;
        }
        if trimmed.starts_with("- ") && item_indent.is_none_or(|indent| indent == at) {
            item_indent = Some(at);
            items.push(i);
        }
    }
    items
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The YAML scalar for a path: plain when it is plain-safe, else quoted.
fn scalar(path: &str) -> String {
    if !path.is_empty()
        && !path.starts_with('-')
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._/-".contains(c))
    {
        path.to_string()
    } else {
        serde_json::to_string(path).unwrap_or_default()
    }
}

/// `text` with one `specs.roots` edit applied textually, then checked:
/// the result must parse to `text`'s document with exactly that edit.
fn edit_spec_root(text: &str, edit: &RootConfigEdit) -> Result<String, String> {
    let nl = newline_of(text);
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let refuse = |what: &str| {
        format!(
            "could not rewrite canon.yaml `specs.roots` safely ({what}); set it by hand: {}",
            describe_root_edit(edit)
        )
    };
    let rewritten = match edit {
        RootConfigEdit::Section { new_root, former } => {
            let mut out = text.to_string();
            if !out.is_empty() {
                if !out.ends_with('\n') {
                    out.push_str(nl);
                }
                out.push_str(nl);
            }
            for line in [
                "# The .feature corpus: <root>/kind=feature/area=<area>/<surface>.feature."
                    .to_string(),
                "# `canon migrate` moved it from `former_roots`; reviews pinned before".to_string(),
                "# the move still find their scenarios there.".to_string(),
                "specs:".to_string(),
                "  roots:".to_string(),
                "    - id: root".to_string(),
                format!("      root: {}", scalar(new_root)),
                format!("      former_roots: [{}]", scalar(former)),
            ] {
                out.push_str(&line);
                out.push_str(nl);
            }
            out
        }
        RootConfigEdit::Entry {
            index,
            new_root,
            former,
            explicit_root,
        } => {
            let span =
                section(&lines, "specs").ok_or_else(|| refuse("no top-level `specs:` block"))?;
            let items = list_items(&lines, span, "roots");
            let first = *items
                .get(*index)
                .ok_or_else(|| refuse("its `roots:` entries are not a block list"))?;
            let last = items.get(index + 1).copied().unwrap_or(span.1);
            let key_of = |line: &str, key: &str| -> Option<usize> {
                let trimmed = line.trim_start();
                let body = trimmed.strip_prefix("- ").unwrap_or(trimmed);
                body.strip_prefix(key)
                    .is_some_and(|rest| rest.starts_with(':'))
                    .then(|| line.len() - body.len())
            };
            let mut out: Vec<String> = lines.iter().map(std::string::ToString::to_string).collect();
            let ending = |line: &str| {
                if line.ends_with("\r\n") {
                    "\r\n"
                } else if line.ends_with('\n') {
                    "\n"
                } else {
                    nl
                }
            };
            if *explicit_root {
                let at = (first..last)
                    .find(|&i| key_of(lines[i], "root").is_some())
                    .ok_or_else(|| refuse("no `root:` line in the entry"))?;
                let line = lines[at];
                let col = key_of(line, "root").unwrap_or_default();
                let value = line[col + "root:".len()..].trim_end_matches(['\r', '\n']);
                let comment = value
                    .find(" #")
                    .map_or_default(|i| &value[value[..=i].trim_end().len()..]);
                out[at] = format!(
                    "{}root: {}{comment}{}",
                    &line[..col],
                    scalar(new_root),
                    ending(line)
                );
                out.insert(
                    at + 1,
                    format!(
                        "{}former_roots: [{}]{}",
                        " ".repeat(col),
                        scalar(former),
                        ending(line)
                    ),
                );
            } else {
                let at = (first..last)
                    .find(|&i| key_of(lines[i], "id").is_some())
                    .ok_or_else(|| refuse("no `id:` line in the entry"))?;
                let col = key_of(lines[at], "id").unwrap_or_default();
                let end = (first..last)
                    .rev()
                    .find(|&i| !lines[i].trim().is_empty())
                    .unwrap_or(at);
                let line = lines[end];
                if !line.ends_with('\n') {
                    out[end].push_str(nl);
                }
                out.insert(
                    end + 1,
                    format!(
                        "{}former_roots: [{}]{}",
                        " ".repeat(col),
                        scalar(former),
                        ending(line)
                    ),
                );
            }
            out.concat()
        }
    };
    let expected = |text: &str| -> Option<Value> {
        let mut doc: Value = serde_yaml::from_str(text).ok()?;
        let map = doc.as_mapping_mut()?;
        let entry = match edit {
            RootConfigEdit::Section { .. } => {
                let mut roots = serde_yaml::Mapping::new();
                roots.insert(
                    "roots".into(),
                    Value::Sequence(vec![Value::Mapping(serde_yaml::Mapping::from_iter([(
                        "id".into(),
                        "root".into(),
                    )]))]),
                );
                map.insert("specs".into(), Value::Mapping(roots));
                map.get_mut("specs")?.get_mut("roots")?.get_mut(0)?
            }
            RootConfigEdit::Entry { index, .. } => {
                map.get_mut("specs")?.get_mut("roots")?.get_mut(*index)?
            }
        };
        let entry = entry.as_mapping_mut()?;
        let (new_root, former, explicit) = match edit {
            RootConfigEdit::Section { new_root, former } => (new_root, former, true),
            RootConfigEdit::Entry {
                new_root,
                former,
                explicit_root,
                ..
            } => (new_root, former, *explicit_root),
        };
        if explicit {
            entry.insert("root".into(), new_root.as_str().into());
        }
        let mut formers = entry
            .get("former_roots")
            .and_then(Value::as_sequence)
            .cloned()
            .unwrap_or_default();
        formers.push(former.as_str().into());
        entry.insert("former_roots".into(), Value::Sequence(formers));
        Some(doc)
    };
    let parsed: Option<Value> = serde_yaml::from_str(&rewritten).ok();
    if parsed.is_none() || parsed != expected(text) {
        return Err(refuse(
            "the edited file would not parse to exactly that change",
        ));
    }
    Ok(rewritten)
}

fn describe_root_edit(edit: &RootConfigEdit) -> String {
    match edit {
        RootConfigEdit::Section { new_root, former } => format!(
            "`specs: {{ roots: [{{ id: root, root: {new_root}, former_roots: [{former}] }}] }}`"
        ),
        RootConfigEdit::Entry {
            index,
            new_root,
            former,
            ..
        } => {
            format!("`specs.roots[{index}]` with `root: {new_root}` and `former_roots: [{former}]`")
        }
    }
}

/// `text` without `plans.sources[index]`, an empty list written `[]`,
/// checked like [`edit_spec_root`].
fn drop_plan_source(text: &str, index: usize) -> Result<String, String> {
    let refuse = || {
        "could not remove the `{ dialect: openspec, root: . }` plans source from canon.yaml safely; remove it by hand".to_string()
    };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let span = section(&lines, "plans").ok_or_else(refuse)?;
    let items = list_items(&lines, span, "sources");
    let first = *items.get(index).ok_or_else(refuse)?;
    let item_indent = indent(lines[first]);
    let mut last = items.get(index + 1).copied().unwrap_or(span.1);
    // Comments and blank lines after the entry belong to what follows.
    while last > first + 1 && {
        let line = lines[last - 1];
        line.trim().is_empty()
            || (line.trim_start().starts_with('#') && indent(line) <= item_indent)
    } {
        last -= 1;
    }
    let mut out: Vec<String> = lines.iter().map(std::string::ToString::to_string).collect();
    out.drain(first..last);
    if items.len() == 1 {
        let key = (span.0..first)
            .rev()
            .find(|&i| lines[i].trim_start().starts_with("sources:"))
            .ok_or_else(refuse)?;
        let line = lines[key];
        let ending = if line.ends_with("\r\n") {
            "\r\n"
        } else if line.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        out[key] = format!("{}sources: []{ending}", &line[..indent(line)]);
    }
    let rewritten = out.concat();
    let expected = (|| -> Option<Value> {
        let mut doc: Value = serde_yaml::from_str(text).ok()?;
        let sources = doc
            .get_mut("plans")?
            .get_mut("sources")?
            .as_sequence_mut()?;
        sources.remove(index);
        Some(doc)
    })();
    let parsed: Option<Value> = serde_yaml::from_str(&rewritten).ok();
    if parsed.is_none() || parsed != expected {
        return Err(refuse());
    }
    Ok(rewritten)
}

/// `text` with `plans: { sources: [{ dialect: openspec, root: . }] }` appended in block form, in the file's newline: the
/// file has no `plans:` key. Checked like [`edit_spec_root`]: the result parses to the document with that key and no other
/// key changed.
fn add_plan_source(text: &str) -> Result<String, String> {
    let refuse = || {
        "could not add the plans source `{ dialect: openspec, root: . }` to canon.yaml safely; add it by hand".to_string()
    };
    let newline = newline_of(text);
    let mut rewritten = text.to_string();
    if !rewritten.is_empty() && !rewritten.ends_with('\n') {
        rewritten.push_str(newline);
    }
    for line in [
        "plans:",
        "  sources:",
        "    - dialect: openspec",
        "      root: .",
    ] {
        rewritten.push_str(line);
        rewritten.push_str(newline);
    }
    let expected = (|| -> Option<Value> {
        let mut doc: Value = if text.trim().is_empty() {
            Value::Mapping(serde_yaml::Mapping::new())
        } else {
            serde_yaml::from_str(text).ok()?
        };
        let source = Value::Mapping(serde_yaml::Mapping::from_iter([
            ("dialect".into(), "openspec".into()),
            ("root".into(), ".".into()),
        ]));
        let plans = Value::Mapping(serde_yaml::Mapping::from_iter([(
            "sources".into(),
            Value::Sequence(vec![source]),
        )]));
        doc.as_mapping_mut()?.insert("plans".into(), plans);
        Some(doc)
    })();
    let parsed: Option<Value> = serde_yaml::from_str(&rewritten).ok();
    if parsed.is_none() || parsed != expected {
        return Err(refuse());
    }
    Ok(rewritten)
}

fn rel(repo: &Path, path: &Path) -> String {
    path.strip_prefix(repo)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The 0.30 renaming's lines of the plan.
fn print_names(names: &migrate_names::Plan, log: &mut crate::json_out::Log) {
    if names.renames() {
        log.line(format!(
            "canon migrate: plan: rename {} record file(s) to the 0.30 rule (`kind=<kind>/<components>_<digest8>.json`; evidence is `kind=evidence`, its body's kind value and digest change), before any other step",
            names.moves.len()
        ));
        let old = names.moves.iter().filter(|m| m.evidence.is_some()).count();
        if old > 0 {
            log.line(format!("canon migrate: plan: record the 0.29 key, 12-hex digest and body of each of the {old} evidence file(s) first; the pre-0.23 review pins are judged against that record"));
        }
        if let Some(rows) = &names.sqlite {
            log.line(format!(
                "canon migrate: plan: re-key {} sqlite row(s)",
                rows.rekeys.len()
            ));
        }
    }
    if !names.gitignore_lines.is_empty() {
        log.line(
            "canon migrate: plan: .gitignore: `kind=evidence_record` becomes `kind=evidence`"
                .to_string(),
        );
    }
}

/// The storage step's lines of the plan.
fn print_storage(step: &migrate_storage::Step, log: &mut crate::json_out::Log) {
    if let Some(detail) = storage_detail(step) {
        log.line(format!("canon migrate: plan: canon.yaml: {detail}"));
    }
    for item in &step.not_carried {
        log.line(format!("canon migrate: note: {}", item.message));
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "each argument is one part of the migration plan that the step prints or lists"
)]
fn print_plan(
    repo: &Path,
    plan: &Plan,
    progress: &migrate_progress::Step,
    names: &migrate_names::Plan,
    storage: &migrate_storage::Step,
    briefs: &migrate_briefs::Plan,
    retired: &migrate_retired::Plan,
    config_changes: bool,
    index_changes: bool,
    log: &mut crate::json_out::Log,
) {
    for line in progress.lines() {
        log.line(line);
    }
    for line in briefs.lines() {
        log.line(line);
    }
    print_names(names, log);
    print_storage(storage, log);
    for line in retired.lines() {
        log.line(line);
    }
    let names_work = !progress.is_empty()
        || names.renames()
        || !names.gitignore_lines.is_empty()
        || !storage.is_empty()
        || !retired.is_empty();
    if !plan.changes_files() && plan.left.is_empty() {
        if !names_work && briefs.is_empty() {
            log.line("canon migrate: nothing to migrate; the repo is on the 0.17 layout, the 0.30 names and the `storage:` setting");
        }
        if index_changes {
            log.line("canon migrate: plan: rebuild the scenario index (full sync)");
        }
        return;
    }
    log.line("canon migrate: plan:");
    for root in &plan.roots {
        let config = match &root.config {
            Some(RootConfigEdit::Entry { new_root, former, explicit_root: true, .. }) => format!("; canon.yaml root: {new_root}, former_roots: [{former}]"),
            Some(RootConfigEdit::Entry { former, explicit_root: false, .. }) => format!("; canon.yaml former_roots: [{former}]"),
            Some(RootConfigEdit::Section { new_root, former }) => format!("; canon.yaml gains specs.roots: id root, root: {new_root}, former_roots: [{former}]"),
            None => String::new(),
        };
        match &root.from {
            Some(from) => log.line(format!("  move {} -> {} (spec root `{}`{config})", rel(repo, from), rel(repo, &root.to), root.id)),
            None => log.line(format!("  spec root `{}` is already at {} (an earlier run stopped before writing canon.yaml){config}", root.id, rel(repo, &root.to))),
        }
    }
    for change in &plan.changes {
        log.line(format!(
            "  move {} -> {} (proposal.md -> brief.md; written by `canon changes create`)",
            rel(repo, &change.from),
            rel(repo, &change.to)
        ));
    }
    for rename in &plan.renames {
        log.line(format!(
            "  rename {} -> {} (an earlier run moved change `{}` and stopped before this rename)",
            rel(repo, &rename.from),
            rel(repo, &rename.to),
            rename.change.as_str()
        ));
    }
    for (change, dir) in &plan.reimport {
        log.line(format!("  re-import change `{}` from {} (an earlier run moved it and stopped before re-importing it)", change.as_str(), rel(repo, dir)));
    }
    for brief in &plan.briefs {
        log.line(format!(
            "  write {} (Source: {}; Approved: {}); the Approved: line stays in {}, which canon does not edit",
            rel(repo, &brief.path),
            brief.source,
            brief.approval,
            brief.source
        ));
    }
    if plan.drop_source.is_some() {
        log.line("  canon.yaml: remove the plans source `{ dialect: openspec, root: . }` canon init wrote; no change is left under it".to_string());
    }
    if plan.add_source {
        log.line("  canon.yaml: add the plans source `{ dialect: openspec, root: . }`: change material stays under openspec/changes/, and canon reads external plans only from `plans.sources`".to_string());
    }
    for line in &plan.comments {
        log.line(format!(
            "  canon.yaml line {}: `{}` -> `{}` (a scaffold comment an earlier `canon init` wrote)",
            line.line,
            line.old.trim_start(),
            line.new.trim_start()
        ));
    }
    if let Some(gitkeep) = &plan.gitkeep {
        log.line(format!(
            "  remove {} (canon init's placeholder for that source)",
            rel(repo, gitkeep)
        ));
    }
    if let Some(providers) = &plan.providers {
        log.line(format!(
            "  canon.yaml: skills.providers: [{}] (from the install lock)",
            providers
                .iter()
                .map(|p| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !plan.gitignore.is_empty() {
        log.line(format!("  .gitignore: add {}", plan.gitignore.join(", ")));
    }
    for effect in plan.legacy.effects() {
        log.line(safety::effect_line(&effect));
    }
    for note in plan.legacy.notes() {
        log.line(format!("  {note}"));
    }
    if config_changes {
        log.line("  canon.yaml: every other byte kept");
    }
    if index_changes {
        log.line("  rebuild the scenario index (full sync)");
    }
    for left in &plan.left {
        log.line(format!("  left: {left}"));
    }
}

/// What [`apply`] got through.
struct Applied {
    roots: usize,
    /// Every pointer brief was written (so the openspec source may go).
    briefs_done: bool,
    error: Option<String>,
}

/// Perform the plan's file moves and writes, stopping at the first
/// failure ([`Applied`]).
fn apply(repo: &Path, plan: &Plan, git: bool, log: &mut crate::json_out::Log) -> Applied {
    let mut applied = Applied {
        roots: 0,
        briefs_done: false,
        error: None,
    };
    for root in &plan.roots {
        if let Some(from) = &root.from {
            if let Err(e) = move_dir(repo, from, &root.to, git) {
                applied.error = Some(e);
                return applied;
            }
            log.line(format!(
                "canon migrate: moved {} -> {}",
                rel(repo, from),
                rel(repo, &root.to)
            ));
        }
        applied.roots += 1;
        for dir in &root.emptied {
            if fs::remove_dir(dir).is_err() && dir.is_dir() {
                log.line(format!(
                    "canon migrate: left {} in place; it still holds files canon does not move",
                    rel(repo, dir)
                ));
            }
        }
    }
    for rename in &plan.renames {
        if let Err(e) = move_file(repo, &rename.from, &rename.to, git) {
            applied.error = Some(e);
            return applied;
        }
        log.line(format!(
            "canon migrate: renamed {} -> {}",
            rel(repo, &rename.from),
            rel(repo, &rename.to)
        ));
    }
    for change in &plan.changes {
        if let Err(e) = move_dir(repo, &change.from, &change.to, git) {
            applied.error = Some(e);
            return applied;
        }
        if let Err(e) = move_file(
            repo,
            &change.to.join("proposal.md"),
            &change.to.join("brief.md"),
            git,
        ) {
            // Put the directory back, so nothing is left half-moved.
            let rolled_back = move_dir(repo, &change.to, &change.from, git);
            applied.error = Some(match rolled_back {
                Ok(()) => format!("{e}; moved {} back", rel(repo, &change.from)),
                Err(back) => format!(
                    "{e}; and moving it back failed ({back}), so a rerun finishes the rename in {}",
                    rel(repo, &change.to)
                ),
            });
            return applied;
        }
        log.line(format!(
            "canon migrate: moved {} -> {} (proposal.md -> brief.md)",
            rel(repo, &change.from),
            rel(repo, &change.to)
        ));
    }
    for brief in &plan.briefs {
        let written = fs::create_dir_all(brief.path.parent().unwrap_or(repo)).and_then(|()| {
            fs::write(
                &brief.path,
                format!("Source: {}\n\nApproved: {}\n", brief.source, brief.approval),
            )
        });
        if let Err(e) = written {
            applied.error = Some(format!("failed to write {}: {e}", rel(repo, &brief.path)));
            return applied;
        }
        log.line(format!(
            "canon migrate: wrote {} (Source: {}); the Approved: line left in {} is no longer read",
            rel(repo, &brief.path),
            brief.source,
            brief.source
        ));
    }
    applied.briefs_done = true;
    applied
}

/// Remove `openspec/changes/.gitkeep` and the emptied `openspec/`
/// directories of the source this run dropped. Only empty directories go:
/// whatever else the repo keeps there stays.
fn remove_dropped_source(
    repo: &Path,
    plan: &Plan,
    git: bool,
    log: &mut crate::json_out::Log,
) -> Result<(), String> {
    if let Some(gitkeep) = &plan.gitkeep {
        let removed = if git && is_tracked(repo, gitkeep) {
            git_run(repo, &["rm", "-q", "--", &rel(repo, gitkeep)])
        } else {
            fs::remove_file(gitkeep).map_err(|e| e.to_string())
        };
        removed.map_err(|e| format!("failed to remove {}: {e}", rel(repo, gitkeep)))?;
        log.line(format!("canon migrate: removed {}", rel(repo, gitkeep)));
    }
    for dir in ["openspec/changes/archive", "openspec/changes", "openspec"] {
        let _ = fs::remove_dir(repo.join(dir));
    }
    Ok(())
}

fn move_dir(repo: &Path, from: &Path, to: &Path, git: bool) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", rel(repo, parent)))?;
    }
    if git && is_tracked(repo, from) {
        git_run(repo, &["mv", "--", &rel(repo, from), &rel(repo, to)])
    } else {
        fs::rename(from, to).map_err(|e| {
            format!(
                "failed to move {} -> {}: {e}",
                rel(repo, from),
                rel(repo, to)
            )
        })
    }
}

fn move_file(repo: &Path, from: &Path, to: &Path, git: bool) -> Result<(), String> {
    if to.exists() {
        return Err(format!("{} already exists", rel(repo, to)));
    }
    move_dir(repo, from, to, git)
}

fn git_run(repo: &Path, args: &[&str]) -> Result<(), String> {
    GitCall::new(repo).args(args).run().map(drop).map_err(|e| {
        if e.is_exit() {
            format!("`git {}` failed: {}", args.join(" "), e.stderr_text())
        } else {
            e.to_string()
        }
    })
}

fn git_output(repo: &Path, args: &[&str]) -> Option<String> {
    GitCall::new(repo)
        .args(args)
        .run()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn in_git_work_tree(repo: &Path) -> bool {
    git_output(repo, &["rev-parse", "--is-inside-work-tree"])
        .is_some_and(|out| out.trim() == "true")
}

/// Whether git tracks anything at `path`.
fn is_tracked(repo: &Path, path: &Path) -> bool {
    git_output(repo, &["ls-files", "--", &rel(repo, path)])
        .is_some_and(|out| !out.trim().is_empty())
}

/// `git status` lines for uncommitted changes under `paths`, untracked
/// files included; `None` when they are clean.
fn uncommitted(repo: &Path, paths: &[PathBuf]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let mut args = vec![
        "status".to_string(),
        "--porcelain".to_string(),
        "--untracked-files=all".to_string(),
        "--".to_string(),
    ];
    args.extend(paths.iter().map(|path| rel(repo, path)));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = git_output(repo, &args)?;
    // The progress database is never committed and the progress step moves it: an untracked old file is not a change to commit.
    let lines: Vec<String> = out
        .lines()
        .filter(|line| {
            !line
                .get(3..)
                .is_some_and(|path| migrate_progress::is_progress_file(path.trim_matches('"')))
        })
        .map(|line| format!("  {line}"))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn tracked_index_files(repo: &Path) -> usize {
    git_output(repo, &["ls-files", "--", paths::SCENARIO_INDEX_GITIGNORE])
        .map_or(0, |out| out.lines().count())
}

/// The full index rebuild (module doc). Exit `1` when a root does not
/// sync clean: the migration stands, and `canon inventory sync` lists
/// what to fix. With `seal`, the backup records what the migrate left.
fn rebuild_index(
    repo: &Path,
    mut log: crate::json_out::Log,
    plan: safety::Preview,
    backup_dir: Option<String>,
    seal: bool,
    old_world: &migrate_names::OldWorld,
    json: bool,
) -> u8 {
    match crate::inventory::rebuild(repo, None) {
        Ok(outcome) if outcome.is_clean() => {
            // Nothing planned but the index rebuild, and the rebuild wrote nothing: a repeat that found the repo migrated.
            if plan.effects.iter().all(|effect| effect.action == "rebuild") && outcome.total_written() == 0 {
                crate::json_out::mark_unchanged();
            }
            log.line(format!("canon migrate: rebuilt the scenario index: {} record(s) written", outcome.total_written()));
            // After the index: a pre-0.15 review is judged against the
            // scenario digests the rebuilt index holds.
            let pinned = match crate::incomplete::injected_stop("migrate-pins") {
                Some(stop) => Err(stop.to_string()),
                None => crate::migrate_pins::run_in(repo, None, old_world, true).map_err(|e| e.to_string()),
            };
            match pinned {
                Ok(report) => {
                    for line in report.lines(false) {
                        log.line(line);
                    }
                }
                Err(e) => {
                    return stopped("PINS", format!("the files moved and the index was rebuilt, but the reviews were not pinned to what their evidence says: {e}"), "fix what the message names, then run `canon migrate` again; it finishes the reviews").emit("canon migrate", json);
                }
            }
            // What the migrate left, for `canon migrate-revert` to tell a later change from the migrate's own.
            if let Some(dir) = backup_dir.as_deref().filter(|_| seal) {
                if let Err(e) = migrate_names::seal(repo, &repo.join(dir)).and_then(|()| migrate_progress::seal(repo, &repo.join(dir))) {
                    log.line(format!("canon migrate: note — {e}; `canon migrate-revert` cannot tell later changes from the migrate's own"));
                }
            }
            if json {
                crate::json_out::data("migrate", &MigrateReport { steps: log.into_lines(), backup_dir, index_records_written: Some(outcome.total_written()), index: None, plan });
            }
            0
        }
        Ok(outcome) => {
            crate::say_raw!(json, "{}", crate::inventory::format_human(&outcome));
            crate::incomplete::read_status("read what `canon migrate` changed before it stopped (what changed stays changed; the originals are in .canon/migrate-backup/)");
            crate::cli_error::failed("MIGRATION_INCOMPLETE", "the files moved, but the scenario index rebuild found the problems; fix them, then run `canon inventory sync`").reason("INDEX").hint(atip::Hint::text("run `canon inventory sync` and fix what it reports"))
                .emit_with_data("canon migrate", json, &MigrateReport { steps: log.into_lines(), backup_dir, index_records_written: None, index: Some(serde_json::to_value(crate::inventory::format_json(&outcome)).expect("a report serializes")), plan })
        }
        Err(e) => {
            stopped("INDEX", format!("the files moved, but the scenario index was not rebuilt: {e}; run `canon inventory sync`"), "run `canon inventory sync` and fix what it reports").emit("canon migrate", json)
        }
    }
}

/// A refusal of the plan or its preview, made before anything was changed: `MIGRATION_DENIED` when the system refused a call on a file the
/// plan reads, `MIGRATION_UNAVAILABLE` when it failed one in a way a repeat can pass, `MIGRATION_INVALID` otherwise, with `invalid_hint`.
fn preview_refusal(message: String, invalid_hint: &str) -> CliError {
    let code = crate::read_cause::migration_code_of_text(&message);
    let hint = match code {
        "MIGRATION_DENIED" => "check that the repository's ledger and the system temp directory are readable and writable by this user, then run `canon migrate` again; nothing was changed",
        "MIGRATION_UNAVAILABLE" => "the system failed a call on the files the plan reads in a way a repeat can pass: wait a moment, then run `canon migrate` again; nothing was changed",
        _ => invalid_hint,
    };
    crate::cli_error::refused(code, message).hint(atip::Hint::text(hint))
}

/// `canon migrate` stopped after it had begun changing the repo: `MIGRATION_INCOMPLETE`, whose `reason` says where it stopped (`STOPPED` while
/// moving, `INDEX` while rebuilding the scenario index, `PINS` while pinning the reviews). What it changed stays changed, and `meta.next` leads
/// with the read of what it did.
pub(crate) fn stopped(reason: &'static str, message: impl Into<String>, hint: &str) -> CliError {
    crate::incomplete::read_status("read what `canon migrate` changed before it stopped (what changed stays changed; the originals are in .canon/migrate-backup/)");
    crate::cli_error::failed("MIGRATION_INCOMPLETE", message)
        .reason(reason)
        .hint(atip::Hint::text(hint))
}

/// The paths outside the default scope (`canon.yaml`, `.gitignore`, `AGENTS.md`, `.canon/`) the run's steps read and
/// write, which the snapshot for `canon migrate-revert` covers too.
fn snapshot_paths(plan: &Plan, names: &migrate_names::Plan) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = plan.moved_paths.clone();
    for root in &plan.roots {
        out.extend(root.from.iter().cloned());
        out.push(root.to.clone());
        out.extend(root.emptied.iter().cloned());
    }
    for change in plan.changes.iter().chain(&plan.renames) {
        out.push(change.from.clone());
        out.push(change.to.clone());
    }
    out.extend(plan.briefs.iter().map(|brief| brief.path.clone()));
    if plan.drop_source.is_some() {
        out.push(PathBuf::from("openspec"));
    }
    out.extend(plan.gitkeep.iter().cloned());
    out.extend(
        plan.legacy
            .effects()
            .into_iter()
            .filter_map(|effect| effect.path)
            .map(PathBuf::from),
    );
    out.extend(plan.legacy.backed_up().into_iter().map(PathBuf::from));
    out.extend(
        names
            .moves
            .iter()
            .flat_map(|m| [PathBuf::from(&m.from), PathBuf::from(&m.to)]),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT_ENTRY: &str = "# head\r\nspecs:\r\n  roots:\r\n    - id: canon # own corpus\r\n      root: specs  # the old default\r\n    - id: game\r\n      root: examples/specs\r\nplans:\r\n  sources: []\r\n";

    #[test]
    fn a_root_edit_keeps_comments_and_crlf_and_adds_former_roots() {
        let edit = RootConfigEdit::Entry {
            index: 0,
            new_root: ".canon/specs".into(),
            former: "specs".into(),
            explicit_root: true,
        };
        let out = edit_spec_root(ROOT_ENTRY, &edit).unwrap();
        assert_eq!(
            out,
            "# head\r\nspecs:\r\n  roots:\r\n    - id: canon # own corpus\r\n      root: .canon/specs  # the old default\r\n      former_roots: [specs]\r\n    - id: game\r\n      root: examples/specs\r\nplans:\r\n  sources: []\r\n"
        );
    }

    #[test]
    fn an_entry_without_root_gains_only_former_roots() {
        let text = "specs:\n  roots:\n    - id: root\nwrite:\n  promote: auto\n";
        let edit = RootConfigEdit::Entry {
            index: 0,
            new_root: ".canon/specs".into(),
            former: "specs".into(),
            explicit_root: false,
        };
        assert_eq!(edit_spec_root(text, &edit).unwrap(), "specs:\n  roots:\n    - id: root\n      former_roots: [specs]\nwrite:\n  promote: auto\n");
    }

    #[test]
    fn an_absent_specs_key_gains_a_section() {
        let edit = RootConfigEdit::Section {
            new_root: ".canon/specs".into(),
            former: "specs".into(),
        };
        let out = edit_spec_root("write:\n  promote: auto\n", &edit).unwrap();
        let doc: Value = serde_yaml::from_str(&out).unwrap();
        assert_eq!(
            doc["specs"]["roots"][0]["root"],
            Value::from(".canon/specs")
        );
        assert_eq!(
            doc["specs"]["roots"][0]["former_roots"][0],
            Value::from("specs")
        );
        assert!(
            out.starts_with("write:\n  promote: auto\n\n# The .feature corpus"),
            "{out}"
        );
    }

    #[test]
    fn a_flow_style_roots_list_is_refused_not_guessed() {
        let edit = RootConfigEdit::Entry {
            index: 0,
            new_root: ".canon/specs".into(),
            former: "specs".into(),
            explicit_root: true,
        };
        edit_spec_root("specs: { roots: [{ id: root, root: specs }] }\n", &edit).unwrap_err();
    }

    #[test]
    fn the_init_openspec_source_is_removed_and_an_empty_list_written() {
        let text = "plans:\n  # Where changes live\n  sources:\n    - dialect: openspec\n      root: .\nwrite:\n  promote: auto\n";
        assert_eq!(
            drop_plan_source(text, 0).unwrap(),
            "plans:\n  # Where changes live\n  sources: []\nwrite:\n  promote: auto\n"
        );
        let two = "plans:\n  sources:\n    - dialect: openspec\n      root: .\n    # superpowers\n    - dialect: superpowers\n      root: docs/plans\n";
        assert_eq!(drop_plan_source(two, 0).unwrap(), "plans:\n  sources:\n    # superpowers\n    - dialect: superpowers\n      root: docs/plans\n");
    }
}
