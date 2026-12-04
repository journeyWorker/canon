//! The classified sites of this group (see `sites.rs`).

use super::sites::{site, Kind, Site};

pub const SITES: &[Site] = &[
    site("dashboard_briefs.rs:status_of:APPROVAL_INVALID#1", Kind::Other("the HTTP status the dashboard gives a refusal code (a table of codes to 400), not a check of an argument")),
    site("init.rs:run_init_in:INPUT_INVALID#1", Kind::Domain { command: "init", argument: "language" }),
    site("input.rs:read:INPUT_INVALID#1", Kind::Other("normalizes a non-object transport failure to the input document root (ATIP-0002 4.3); it is not an operation's argument rule")),
    site("input.rs:run_batch:INPUT_INVALID#1", Kind::Other("`--fields` with a batch: the output of a batch declares no `fields` (spec 6.10, 10.9.1), which is where the contract says it; the paging change's")),
    site("query.rs:to_cli_error:QUERY_ARGUMENT_INVALID#1", Kind::Rule { command: "query", rule: "forbids", arguments: &["kind", "change"] }),
    site("query.rs:to_cli_error:QUERY_ARGUMENT_INVALID#2", Kind::Validator { command: "query", arguments: &["kind", "status"] }),
    site("query.rs:to_cli_error:INPUT_INVALID#1", Kind::Validator { command: "query", arguments: &["kind", "status"] }),
    site("retention.rs:check_window:INPUT_INVALID#1", Kind::Validator { command: "export", arguments: &["after", "before"] }),
    site("run/entry.rs:usage_error:INPUT_INVALID#1", Kind::Other("an old schema path in words is refused in favor of an operation id")),
    site("run/entry.rs:usage_error:INPUT_INVALID#2", Kind::Other("the old composite task operand is refused with a structured step carrying id and parent")),
    site("run/entry.rs:usage_error:INPUT_INVALID#3", Kind::Other("a removed record kind is no longer a possible value of the argument")),
    site("run/entry.rs:usage_error:INPUT_INVALID#4", Kind::Other("a removed option is no argument of this operation")),
    site("run/entry.rs:help_json_refusal:INPUT_INVALID#1", Kind::Other("the refusal of `--help` or `--version` with `--json` (spec 4.4.1): it maps a request for text to the envelope, it does not check an argument of a command")),
    site("run/entry.rs:usage_parts:INPUT_INVALID#1", Kind::Other("maps a CLI parser failure to its ATIP reason")),
    site("run/entry.rs:usage_parts:INPUT_INVALID#2", Kind::Other("maps a missing argument when the operation's clap node prints help")),
    site("run/entry.rs:usage_parts:INPUT_INVALID#3", Kind::Other("maps a word that is not a valid operand to a syntax refusal")),
    site("run/entry.rs:usage_parts:INPUT_INVALID#4", Kind::Other("maps repeated --input to a syntax refusal at the document root")),
    site("run/skills.rs:run_skills_get:INPUT_INVALID#1", Kind::Other("missing the required guide id; the catalog declares it required")),
    site("run/skills.rs:skills_error:SKILLS_ARGUMENT_INVALID#1", Kind::Precondition("the install lock names a provider canon does not know: reads the install lock, so it is no argument of the command line")),
    site("run/top.rs:run_query:QUERY_ARGUMENT_INVALID#1", Kind::Precondition("`--include-sensitive` without `query.allow_sensitive: true` in .canon/policy.yaml: reads the policy file")),
    site("run/top.rs:run_regime_show:INPUT_INVALID#1", Kind::Domain { command: "regime-show", argument: "hash" }),
    site("run/top.rs:run_retrieve:INPUT_INVALID#1", Kind::Rule { command: "retrieve", rule: "exactlyOne", arguments: &["regime", "domain"] }),
    site("run/top.rs:run_retrieve:INPUT_INVALID#2", Kind::Rule { command: "retrieve", rule: "exactlyOne", arguments: &["regime", "domain"] }),
    site("run/top.rs:run_retrieve:INPUT_INVALID#3", Kind::Rule { command: "retrieve", rule: "requires", arguments: &["subject", "domain"] }),
    site("run/top.rs:run_retrieve:INPUT_INVALID#4", Kind::Validator { command: "retrieve", arguments: &["for-role", "regime"] }),
    site("search/mod.rs:run_trace:INPUT_INVALID#1", Kind::Domain { command: "trace", argument: "trace" }),
    site("validators.rs:as_validator:INPUT_INVALID#1", Kind::Other("normalizes the reason of a validator refusal; this branch does not make a new refusal")),
    site("validators.rs:as_validator:INPUT_INVALID#2", Kind::Other("finds the corresponding validator declaration to normalize a refusal")),
];
