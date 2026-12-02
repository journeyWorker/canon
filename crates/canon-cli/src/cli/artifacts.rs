//! `canon artifacts` — the clap tree of the group.

use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum ArtifactsCommand {
    /// Check that the artifact store holds every file the latest evidence and current reviews bind
    #[command(after_help = "Checks each bound file against its blob in .canon/artifacts/sha256, the way `canon gate check` does: a blob that hashes to its name is stored, a missing blob whose working-tree file still hashes to the digest is verified by the working tree only, and anything else is a problem (data.problems names each). A blob that is a Git LFS pointer to the recorded digest (a clone that never ran `git lfs pull`) is the state lfs_pointer in data.problems[].blob; `git lfs pull` fetches the bytes.\n\nExit 0 when every file is stored, 1 when one is missing, altered or only an lfs_pointer (data.problems names each), 2 when the store cannot be used.\n\nIt also counts the stale temp files a killed blob write left in .canon/artifacts/sha256 (`.tmp-<sha256>-<pid>-<nanos>`, modified over five minutes ago): data.staleTemps has their files and bytes (unreadable, never 0, when the directory cannot be read) and a line names `canon artifacts prune`, which deletes them. verify deletes nothing, and a temp file never changes the exit.")]
    Verify(ArtifactsVerifyArgs),
    /// Store the bound files of existing evidence records and current reviews in the artifact store (.canon/artifacts/sha256/)
    #[command(after_help = "For records written before canon stored bound bytes (0.11-0.13), and for any evidence file, or file of a current review, whose stored blob was lost. Each attachment whose working-tree file still hashes to the recorded digest is copied into .canon/artifacts/sha256/<hex>; everything else is listed as not stored, with why. A superseded review's files are not stored, as the gate does not check them. Commit the store with the ledger.\n\nWith `storage.attachments: lfs` in canon.yaml it first checks that git-lfs is installed and its filter is set up (ARTIFACTS_STORE_REQUIRED, exit 2, nothing written, when not) and makes sure .canon/artifacts/.gitattributes routes the blobs through the filter.\n\nExit 0 when the pass ran (the gate decides whether an unstored file matters), 2 when the ledger cannot be read, git-lfs is missing for attachments: lfs, or a write fails.")]
    Store(ArtifactsStoreArgs),
    /// Delete the artifact blobs no record binds any more (the bare run previews; --commit --plan-digest deletes)
    #[command(after_help = "Examples:\n  canon artifacts prune\n  canon artifacts prune --keep-days 30\n  canon artifacts prune --commit --plan-digest <PLAN_DIGEST>\n\nThe store only grows: a report written anew on every run adds a blob per run. A blob stays while a record binds it: the latest evidence of a task or of a scenario and the reviews still in effect (what `canon gate check` and `canon artifacts verify` read), a record not promoted yet, and, with --keep-days N, any evidence or review written in the last N days. Every other blob of .canon/artifacts/sha256 is deleted.\n\nThe bare run previews: it says how many blobs and bytes go and stay, why each kept blob stays, lists the blobs to delete a page at a time (--limit, --cursor, --all; the totals are the whole's) and writes nothing. With nothing to delete it says so and offers no --commit. --commit --plan-digest deletes exactly that plan (PLAN_STALE, exit 2, nothing deleted, when evidence or a record changed since). A repo whose records or staging cannot be read in full is refused: a blob is never deleted on a guess. After a prune, `canon artifacts verify` and `canon gate check` answer as before.\n\nA deleted blob leaves the working tree, so commit the removal with the ledger; it stays in git history, and shrinking that history is the repo owner's call, not this command's. A delete that fails stops the run (ARTIFACTS_PRUNE_INCOMPLETE says what was deleted); a new preview lists what remains.\n\nIt also deletes the stale temp files a killed blob write left in .canon/artifacts/sha256 (`.tmp-<sha256>-<pid>-<nanos>`, a regular file modified over five minutes ago; a younger file, a link, a directory or any other name stays): the preview lists them in data.staleTemps, the plan digest covers them, and the commit checks each again under the store lock. A temp file is no finished blob, so deleting it changes no record; one git already tracks must be taken out of the commit. `canon artifacts verify` only counts them.\n\nExit 0 for a preview or a commit, 1 when a delete failed, 2 when the plan is stale or the records or the store cannot be read.")]
    Prune(ArtifactsPruneArgs),
}

#[derive(Debug, Args)]
pub struct ArtifactsVerifyArgs {
    /// Re-hash every stored blob (a blob is always hashed when it is read, so the answer is the same without the flag)
    #[arg(long)]
    pub full: bool,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// Output JSON instead of the human-readable form
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ArtifactsStoreArgs {
    /// Per-file size limit for the artifact store, in MiB
    #[arg(long, value_name = "N", default_value_t = canon_gate::DEFAULT_MAX_ARTIFACT_MIB, value_parser = crate::cli::safe_min1)]
    pub max_artifact_mib: u64,
    #[command(flatten)]
    pub dry_run: crate::cli::DryRunArgs,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// Output JSON instead of the human-readable form
    #[arg(long)]
    pub json: bool,
    #[command(flatten)]
    pub input: crate::cli::InputArgs,
}

#[derive(Debug, Args)]
pub struct ArtifactsPruneArgs {
    /// Also keep the blobs that evidence and reviews written in the last N days bind
    #[arg(long, value_name = "N", value_parser = crate::cli::safe_min1)]
    pub keep_days: Option<u64>,
    #[command(flatten)]
    pub page: crate::paging::PageFlags,
    #[command(flatten)]
    pub safety: crate::cli::SafetyArgs,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// Output JSON instead of the human-readable form
    #[arg(long)]
    pub json: bool,
    #[command(flatten)]
    pub input: crate::cli::InputArgs,
}
