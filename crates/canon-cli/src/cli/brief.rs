//! `canon briefs` — read, check and approve a change's brief.

use clap::{Args, Subcommand};

use canon_model::ChangeId;

#[derive(Debug, Subcommand)]
pub enum BriefCommand {
    /// Show where the change stands and the next one to three steps; never edits
    #[command(
        after_help = "Examples:\n  canon briefs get\n  canon briefs get add-login --json\n\nThe operand names the change; without it the repo's only live change is read."
    )]
    #[command(name = "get")]
    Show(BriefShowArgs),
    /// Read the brief against the rules: blocker and advisory findings (exit 0 clean, 1 blockers, 2 refused)
    Check(BriefCheckArgs),
    /// Record the human's approval of the brief, bound to its text; refused while `briefs check` has blockers. With --delegated, the approval the owner delegated in the policy
    #[command(
        after_help = "Examples:\n  canon briefs approve add-login --approver Ana --note 'Go. Ship the failure flow too.'\n  canon briefs approve add-login add-search fix-sync --approver Ana --note 'All three, go.'\n  canon briefs approve add-login --as orchestrator --actor impl-1 --delegated\n\nSeveral ids take one name, one answer and one timestamp. Every id is checked\nfirst; one refused id refuses the call (the first refused id's code, with a\ndetail for each) and nothing is\nwritten. Writes `Approved: <who> <when> — \"<words>\" (code tree <id>) (brief sha256:<digest>)` into the\nbrief (the digest covers the brief without its `Approved:` lines; the code tree is the work\ntree's as it is now, uncommitted code included, and is left out outside git or with no commit: a\nchore whose approval saw the code tree that is still the current one asks for no evidence) and records\n`canon policy approve` in the same call. Edit the brief afterwards and it reads as\nnot approved (BRIEF_APPROVAL_STALE) until a human answers again and this\nruns again. Run it only from the human's answer, with their words as --note.\n\n--delegated is the one call an agent makes when the owner delegated the approval in\n.canon/policy.yaml (`delegation:`): canon checks the entry, that the policy is approved, and that\nthe brief's latest plan review is an approve by another actor with no open blocker, then writes\n`Approved: <owner> <when> — \"<canon's words>\" (delegated to <role> <actor> under policy <digest> after review <id>) …`.\nIt records no policy approval."
    )]
    Approve(BriefApproveArgs),
}

/// The flags of `briefs get`.
#[derive(Debug, Args)]
pub struct BriefShowArgs {
    /// The change to read (default: the repo's only live change)
    #[arg(id = "id", value_name = "ID", value_parser = crate::subject::parse_change_id)]
    pub change_id: Option<ChangeId>,
    /// Print the brief file's bytes as they are, then a last line with the approval digest `briefs approve` would record (with --json: `body` and `digest` fields); what a human is shown before they answer
    #[arg(long)]
    pub body: bool,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

/// The flags of `briefs check`.
#[derive(Debug, Args)]
pub struct BriefCheckArgs {
    /// The change to read (default: the repo's only live change)
    #[arg(id = "id", value_name = "ID", value_parser = crate::subject::parse_change_id)]
    pub change_id: Option<ChangeId>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

/// The flags of `briefs approve`.
#[derive(Debug, Args)]
pub struct BriefApproveArgs {
    /// Who approved (the human, not the agent). Required unless --delegated
    #[arg(long, value_name = "NAME", value_parser = crate::cli::trimmed)]
    pub approver: Option<String>,
    /// The human's own words. Required unless --delegated
    #[arg(long, value_name = "TEXT")]
    pub note: Option<String>,
    /// Record the human's answer on their behalf: the tool they were asked with (`ask`, `AskUserQuestion`, `chat`); an agent role may run the call only with it
    #[arg(long, value_name = "NAME", value_parser = crate::cli::trimmed)]
    pub relayed_via: Option<String>,
    /// With --relayed-via, where the human answered, one word (`guillotine#169`): kept in the change's `approval-relay.json` beside the digest of the approved brief, never on the `Approved:` line. `canon status` shows it as `approval.relay.ref`; a re-approval without it drops the earlier ref
    #[arg(long, value_name = "REF", value_parser = crate::cli::trimmed)]
    pub relay_ref: Option<String>,
    /// With --relayed-via or --delegated, the agent's actor id (default: the CANON_ACTOR environment variable)
    #[arg(long, env = "CANON_ACTOR", value_name = "ACTOR_ID", value_parser = crate::cli::trimmed)]
    pub actor: Option<String>,
    /// With --relayed-via, the digest `canon briefs get --body` showed the human, as `<change>=<sha256:digest>`, once per change; a brief whose digest differs is refused
    #[arg(long = "digest", value_name = "DIGEST")]
    pub digests: Vec<String>,
    /// Approve under a delegation (`delegation:` in `.canon/policy.yaml`, approved with the policy) instead of a human's answer: the declared role (--as or CANON_ROLE) must hold a `brief-approve` entry, and the latest plan review of each brief (`canon reviews brief`) must be an `approve` by another actor with no open blocker finding. Takes no --approver, --note, --relayed-via or --digest; an unmet condition is DELEGATION_REQUIRED with the condition as its reason, and nothing is written
    #[arg(long)]
    pub delegated: bool,
    /// The changes to approve, one answer for all, none written unless every one is approvable (default: the repo's only live change)
    #[arg(id = "changes", value_name = "CHANGE_ID", value_parser = crate::subject::parse_change_id)]
    pub change_ids: Vec<ChangeId>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
