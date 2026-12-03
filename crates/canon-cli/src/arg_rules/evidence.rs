//! Rows of the commands that record: evidence, reviews, divergences, findings, dispatch.

use atip03::constraint::{Rule, Validator};
use atip::domain::Domain;

use super::{DomainRow, Scope, Tables, ANSWER_RELAYED, CALENDAR, CALENDAR_DATE_TIME, ROLE_DESCRIPTION, NOT_BLANK, ONE_LINE, SESSION_ID, SHA256_HEX, TRIMMED_ONE_LINE, VIA_DESCRIPTION};

/// A risk surface that is not empty, is trimmed and carries no `\n`, `\r` or NUL (the shape every `--surface-ref` has; the
/// `effect:` form and the path rules are the validator's).
const SURFACE_REF: &str = concat!("^", not_white_space!(), "([^\\n\\r\u{0}]*", not_white_space!(), ")?$");
/// A `--report` is `<junit|cucumber|swift-testing>:<path>` with a path.
const REPORT: &str = "^(junit|cucumber|swift-testing):[^\u{0}]+$";
/// A `--prompt-bundle` is `NAME@VERSION`: a name and a version, neither empty, the version without a second `@`.
const PROMPT_BUNDLE: &str = "^[^@]+@[^@]+$";
/// A runtime label (`--reviewer-provider`, `--reviewer-model`, `--reviewer-harness`): not empty, trimmed, no control character.
const RUNTIME_LABEL: &str = SESSION_ID;

/// The message the commands that take `--approver` give for a partial approval.
const APPROVAL_TOGETHER: &str = "The four approval options (`--approver`, `--approval-role`, `--signature-file`, `--approval-at`) go together: giving one needs the other three.";

pub(crate) static TABLES: Tables = Tables {
    rules: &[
        ("divergence accept", &[Rule::requires("approver", &["relayed-via"]), Rule::requires("note", &["relayed-via"])]),
        ("divergence add", &[Rule::requires_in("state", &["deferred"], &["reason", "expiry"]).code("DIVERGENCE_ARGUMENT_INVALID").help("A deferred divergence records why it is deferred and when the deferral lapses.")]),
        (
            "evidence add",
            &[
                Rule::at_least_one(&["class", "report"]),
                Rule::at_least_one(&["ref", "report"]),
                Rule::at_least_one(&["task", "scenario", "all-scenarios"]).code("EVIDENCE_REQUIRED").help("A record needs a coverage subject: a task, a scenario, or one record per scenario of a report."),
                Rule::forbids("all-scenarios", &["scenario", "task", "report-case", "approver", "approval-role", "signature-file", "approval-at"])
                    .code("EVIDENCE_ARGUMENT_CONFLICT")
                    .help("--all-scenarios writes one record per scenario its report owns, so it names no single subject."),
                Rule::requires("all-scenarios", &["report"]).code("EVIDENCE_ARGUMENT_REQUIRED").help("--all-scenarios splits a --report by the scenario each case belongs to.").says("--all-scenarios splits a --report by the scenario each case belongs to, and no --report was given: none was given"),
                Rule::requires("from-ci", &["all-scenarios", "ref"])
                    .code("EVIDENCE_ARGUMENT_REQUIRED")
                    .help("--from-ci records the whole suite: it needs --all-scenarios and an explicit --ref, the command line that ran it."),
                Rule::forbids("from-ci", &["rev", "verdict"])
                    .code("EVIDENCE_ARGUMENT_CONFLICT")
                    .help("--from-ci records the work tree the tests ran in and the verdicts of the report's own cases."),
                Rule::requires("report-case", &["report"]).code("EVIDENCE_ARGUMENT_REQUIRED").help("--report-case names a case of a --report."),
                Rule::requires("command-result", &["summary"]).code("EVIDENCE_ARGUMENT_REQUIRED").help("The captured output backs a --summary."),
                Rule::requires("approver", &["approval-role", "signature-file", "approval-at"]).code("EVIDENCE_APPROVAL_REQUIRED").help(APPROVAL_TOGETHER),
                Rule::requires("approval-role", &["approver", "signature-file", "approval-at"]).code("EVIDENCE_APPROVAL_REQUIRED").help(APPROVAL_TOGETHER),
                Rule::requires("signature-file", &["approver", "approval-role", "approval-at"]).code("EVIDENCE_APPROVAL_REQUIRED").help(APPROVAL_TOGETHER),
                Rule::requires("approval-at", &["approver", "approval-role", "signature-file"]).code("EVIDENCE_APPROVAL_REQUIRED").help(APPROVAL_TOGETHER),
            ],
        ),
        (
            "evidence audit",
            &[
                Rule::requires("report-case", &["report"]).code("EVIDENCE_ARGUMENT_REQUIRED").help("--report-case names a case of a --report."),
                Rule::requires("command-result", &["summary"]).code("EVIDENCE_ARGUMENT_REQUIRED").help("The captured output backs a --summary."),
            ],
        ),
        ("evidence approval-payload", &[Rule::at_least_one(&["task", "scenario"]).code("EVIDENCE_REQUIRED").help("An approval is for a task or a scenario.")]),
        (
            "finding add",
            &[
                Rule::at_most_one(&["introduced-rev", "introduced-unknown"]).code("FINDING_ARGUMENT_INVALID").help("A finding names the commit that introduced the defect or says it is not known, never both."),
                Rule::requires("resolution-rev", &["disposition"]).code("FINDING_RESOLUTION_REV_CONFLICT").help("Only a `fixed` finding was closed by a commit."),
                Rule::forbids_in("disposition", &["open", "rejected", "deferred"], &["resolution-rev"]).code("FINDING_RESOLUTION_REV_CONFLICT").help("Only a `fixed` finding was closed by a commit."),
            ],
        ),
        (
            "finding close",
            &[
                Rule::requires_in("disposition", &["rejected", "deferred"], &["reason"]).code("FINDING_REASON_REQUIRED").help("A rejected or deferred finding records why.").says("a rejected or deferred finding records why: --reason is required with --disposition rejected or deferred").hint("canon finding close <CHANGE_ID> --round <N> --seq <N> --disposition {value} --reason \"<WHY>\""),
                Rule::forbids_in("disposition", &["rejected", "deferred"], &["resolution-rev"]).code("FINDING_RESOLUTION_REV_CONFLICT").help("Only a `fixed` finding was closed by a commit."),
            ],
        ),
        ("dispatch begin", &[Rule::requires("skill-digest", &["skill"]).code("DISPATCH_ARGUMENT_INVALID").help("A skill digest is the digest of a named skill.")]),
    ],
    validators: &[
        (
            "divergence add",
            &[Validator {
                arguments: &["expiry"],
                code: "INPUT_INVALID",
                description: CALENDAR,
                rejects: &["canon divergence add auth.login.01 --actor alice --role reviewer --expiry 2026-02-30"],
            }],
        ),
        (
            "divergence defer",
            &[Validator {
                arguments: &["expiry"],
                code: "INPUT_INVALID",
                description: CALENDAR,
                rejects: &["canon divergence defer auth.login.01 --actor alice --reason \"waiting on the vendor\" --expiry 2026-02-30 --role reviewer"],
            }],
        ),
        (
            "divergence accept",
            &[
                Validator {
                    arguments: &["expiry"],
                    code: "INPUT_INVALID",
                    description: CALENDAR,
                    rejects: &["canon divergence accept auth.login.01 --actor alice --reason \"the engine drops the event\" --tracking https://example.com/engine/issues/118 --expiry 2026-02-30 --role reviewer"],
                },
                Validator {
                    arguments: &["role"],
                    code: "DIVERGENCE_DENIED",
                    description: "`--role`, when given, names the reviewer step: only a reviewer step accepts a divergence (a role that is only declared with `--as` is judged after the repository is read).",
                    rejects: &["canon divergence accept auth.login.01 --actor alice --reason \"the engine drops the event\" --tracking https://example.com/engine/issues/118 --role implementer"],
                },
                Validator {
                    arguments: &["relayed-via", "as"],
                    code: "INPUT_INVALID",
                    description: ROLE_DESCRIPTION,
                    rejects: &["canon divergence accept auth.login.01 --actor alice --reason \"the engine drops the event\" --tracking https://example.com/engine/issues/118 --role reviewer --relayed-via ask --approver alice --note ok"],
                },
                Validator {
                    arguments: &["relayed-via"],
                    code: "INPUT_INVALID",
                    description: VIA_DESCRIPTION,
                    rejects: &["canon divergence accept auth.login.01 --actor alice --reason \"the engine drops the event\" --tracking https://example.com/engine/issues/118 --role reviewer --relayed-via \"a b\" --as implementer --approver alice --note ok"],
                },
                Validator {
                    arguments: &["relayed-via", "approver", "note"],
                    code: "INPUT_INVALID",
                    description: ANSWER_RELAYED,
                    rejects: &["canon divergence accept auth.login.01 --actor alice --reason \"the engine drops the event\" --tracking https://example.com/engine/issues/118 --role reviewer --relayed-via ask --as implementer --approver alice --note \" \""],
                },
            ],
        ),
        (
            "divergence list",
            &[Validator { arguments: &["as-of"], code: "INPUT_INVALID", description: CALENDAR, rejects: &["canon divergence list --as-of 2026-02-30"] }],
        ),
        (
            "evidence add",
            &[
                Validator {
                    arguments: &["approval-at"],
                    code: "INPUT_INVALID",
                    description: CALENDAR_DATE_TIME,
                    rejects: &["canon evidence add --scenario auth.login.01 --class test-run --ref \"npm test\" --role implementer --approver alice --approval-role human --signature-file approval.sig --approval-at 2026-02-30T10:00:00Z"],
                },
                Validator {
                    arguments: &["surface-ref"],
                    code: "INPUT_INVALID",
                    description: "A risk surface is `effect:<kebab-slug>` (lowercase letters and digits in hyphen-separated parts) or a repository-relative path: not absolute and with no `..` component.",
                    rejects: &[
                        "canon evidence add --scenario auth.login.01 --class test-run --ref \"npm test\" --role implementer --surface-ref /etc/passwd",
                        "canon evidence add --scenario auth.login.01 --class test-run --ref \"npm test\" --role implementer --surface-ref ../outside",
                        "canon evidence add --scenario auth.login.01 --class test-run --ref \"npm test\" --role implementer --surface-ref effect:Bad",
                    ],
                },
                Validator {
                    arguments: &["class"],
                    code: "EVIDENCE_ARGUMENT_INVALID",
                    description: "`--class audit` is refused: an external evaluator's re-audit is `canon evidence audit`.",
                    rejects: &["canon evidence add --scenario auth.login.01 --class audit --ref \"npm test\" --role implementer"],
                },
                Validator {
                    arguments: &["artifact", "scenario", "all-scenarios"],
                    code: "EVIDENCE_ARGUMENT_CONFLICT",
                    description: "An `--artifact` binds to one record. Without `--all-scenarios` a scoped `--artifact <scenario-id>=<path>` must name the record's own `--scenario`; with `--all-scenarios` every `--artifact` must be scoped (a bare path would bind to every record of the batch). The part before the first `=` is a scope only when it is shaped like a scenario id.",
                    rejects: &[
                        "canon evidence add --scenario auth.login.01 --class test-run --ref \"npm test\" --role implementer --artifact auth.login.02=shot.png",
                        "canon evidence add --all-scenarios --report junit:report.xml --role implementer --artifact shot.png",
                    ],
                },
            ],
        ),
        (
            "evidence audit",
            &[Validator {
                arguments: &["artifact", "scenario"],
                code: "EVIDENCE_ARGUMENT_CONFLICT",
                description: "An `--artifact` binds to one record: a scoped `--artifact <scenario-id>=<path>` must name the audited scenario. The part before the first `=` is a scope only when it is shaped like a scenario id.",
                rejects: &["canon evidence audit auth.login.01 --ref audit-report.json --evaluator eval-1 --evaluator-version 2.1 --evaluator-digest 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef --audit-result confirmed --role implementer --artifact auth.login.02=shot.png"],
            }],
        ),
        (
            "evidence approval-payload",
            &[
                Validator {
                    arguments: &["approval-at"],
                    code: "INPUT_INVALID",
                    description: CALENDAR_DATE_TIME,
                    rejects: &["canon evidence approval-payload --scenario auth.login.01 --project root --approver alice --approval-at 2026-02-30T10:00:00Z"],
                },
                Validator {
                    arguments: &["surface-ref"],
                    code: "INPUT_INVALID",
                    description: "A risk surface is `effect:<kebab-slug>` (lowercase letters and digits in hyphen-separated parts) or a repository-relative path: not absolute and with no `..` component.",
                    rejects: &[
                        "canon evidence approval-payload --scenario auth.login.01 --project root --approver alice --approval-at 2030-01-01T00:00:00Z --surface-ref /etc/passwd",
                        "canon evidence approval-payload --scenario auth.login.01 --project root --approver alice --approval-at 2030-01-01T00:00:00Z --surface-ref ../outside",
                        "canon evidence approval-payload --scenario auth.login.01 --project root --approver alice --approval-at 2030-01-01T00:00:00Z --surface-ref effect:Bad",
                    ],
                },
            ],
        ),
        (
            "finding add",
            &[
                Validator {
                    arguments: &["severity", "introduced-rev", "introduced-unknown"],
                    code: "FINDING_INTRODUCED_REQUIRED",
                    description: "A new `blocker` or `should-fix` finding needs `--introduced-rev` (the commit that introduced the defect) or `--introduced-unknown` (it is not known); a `note` needs neither.",
                    rejects: &["canon finding add --change add-login --round 1 --seq 2 --severity blocker --actor alice --summary \"Token is logged\""],
                },
                Validator {
                    arguments: &["introduced-rev"],
                    code: "INPUT_INVALID",
                    description: "`--introduced-rev` names the commit that introduced the defect: the value `self` is refused (to record a defect found in one's own work, set `--actor`).",
                    rejects: &["canon finding add --change add-login --round 1 --seq 2 --severity note --actor alice --summary \"Token is logged\" --introduced-rev self"],
                },
            ],
        ),
        (
            "dispatch begin",
            &[Validator {
                arguments: &["role", "regime"],
                code: "DISPATCH_ROLE_CONFLICT",
                description: "`--role` must equal the first segment of `--regime` (`<role>/<repo>/<area>/<hash>`).",
                rejects: &["canon dispatch begin --regime implementer/my-repo/api/abcdef012345 --role reviewer"],
            }],
        ),
    ],
    domains: &[
        // evidence add / audit: the checks run_add makes on the strings it records.
        DomainRow::new(Scope::Arguments(&["evidence add"], "class"), Domain::matching(NOT_BLANK), "EVIDENCE_ARGUMENT_INVALID").inside(&["test-run", " a "]).outside(&["", " ", "\t"]),
        DomainRow::new(Scope::Arguments(&["evidence add", "evidence audit"], "ref"), Domain::matching(NOT_BLANK), "EVIDENCE_ARGUMENT_INVALID").inside(&["npm test", " a "]).outside(&["", " ", "\t"]),
        DomainRow::new(Scope::Arguments(&["evidence audit"], "evaluator"), Domain::matching(TRIMMED_ONE_LINE), "EVIDENCE_ARGUMENT_INVALID").inside(&["eval-1", "a b"]).outside(&["", " a", "a ", "a\nb"]),
        DomainRow::new(Scope::Arguments(&["evidence audit"], "evaluator-version"), Domain::matching(TRIMMED_ONE_LINE), "EVIDENCE_ARGUMENT_INVALID").inside(&["2.1", "a b"]).outside(&["", " 1", "1 ", "1\n2"]),
        DomainRow::new(Scope::Arguments(&["evidence audit"], "evaluator-digest"), Domain::matching(SHA256_HEX), "EVIDENCE_ARGUMENT_INVALID")
            .inside(&["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"])
            .outside(&["", "0123456789abcdef", "0123456789ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0"]),
        DomainRow::new(Scope::Arguments(&["evidence add", "evidence approval-payload"], "surface-ref"), Domain::matching(SURFACE_REF), "INPUT_INVALID").inside(&["src/lib.rs", "effect:payments", "a b"]).outside(&["", " a", "a ", "a\nb", "a\rb"]),
        DomainRow::new(Scope::Arguments(&["evidence add", "evidence audit"], "report"), Domain::matching(REPORT), "INPUT_INVALID").inside(&["junit:r.xml", "cucumber:r.json", "swift-testing:e.jsonl", "junit:a:b"]).outside(&["r.xml", "junit:", "mocha:r.xml", ":r.xml", "JUnit:r.xml"]),
        // review: the runtime labels clap's value parser reads.
        DomainRow::new(Scope::Arguments(&["review scenario", "review change", "review brief"], "reviewer-provider"), Domain::matching(RUNTIME_LABEL), "INPUT_INVALID").inside(&["anthropic", "a b"]).outside(&["", " a", "a ", "a\tb", "a\nb"]),
        DomainRow::new(Scope::Arguments(&["review scenario", "review change", "review brief"], "reviewer-model"), Domain::matching(RUNTIME_LABEL), "INPUT_INVALID").inside(&["claude-sonnet-5", "a b"]).outside(&["", " a", "a ", "a\tb", "a\nb"]),
        DomainRow::new(Scope::Arguments(&["review scenario", "review change", "review brief"], "reviewer-harness"), Domain::matching(RUNTIME_LABEL), "INPUT_INVALID").inside(&["omp", "a b"]).outside(&["", " a", "a ", "a\tb", "a\nb"]),
        // divergence accept.
        DomainRow::new(Scope::Arguments(&["divergence accept"], "tracking"), Domain::matching(NOT_BLANK), "DIVERGENCE_ARGUMENT_INVALID").says("is empty: a blank tracking reference names no issue").inside(&["https://example.com/issues/1", " a "]).outside(&["", " ", "\t"]),
        // finding add / close.
        DomainRow::new(Scope::Arguments(&["finding add", "finding close"], "round"), Domain::at_least(1), "FINDING_ARGUMENT_INVALID"),
        DomainRow::new(Scope::Arguments(&["finding add", "finding close"], "seq"), Domain::at_least(1), "FINDING_ARGUMENT_INVALID"),
        DomainRow::new(Scope::Arguments(&["finding add"], "file-ref"), Domain::matching(ONE_LINE), "FINDING_ARGUMENT_INVALID").inside(&["src/main.rs:120-134", ""]).outside(&["a\nb", "a\u{85}b"]),
        DomainRow::new(Scope::Arguments(&["finding add"], "introduced-rev"), Domain::matching(NOT_BLANK), "INPUT_INVALID").inside(&["HEAD~1", " a "]).outside(&["", " ", "\t"]),
        // dispatch begin.
        DomainRow::new(Scope::Arguments(&["dispatch begin"], "prompt-bundle"), Domain::matching(PROMPT_BUNDLE), "INPUT_INVALID").inside(&["bundle@1", "a@b.c"]).outside(&["bundle", "@1", "bundle@", "a@b@c", ""]),
    ],
};
