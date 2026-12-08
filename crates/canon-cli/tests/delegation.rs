//! Approval delegation (0.46 `canon-0-46-approval-delegation`) against the built `canon` binary: the policy's `delegation:` key, the plan review
//! (`canon review brief`), `canon brief approve --delegated`, its refusals, and where a delegation shows. The tests read machine fields only (codes,
//! reasons, fields, exit values, ids, counts, bytes), never the wording of a message, hint or note.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

type Files = Vec<(String, Vec<u8>)>;

fn git_seed(repo: &Path) {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "t"],
        &["config", "user.email", "t@example.com"],
        &["commit", "-q", "--allow-empty", "-m", "x"],
    ] {
        let out = Command::new("git")
            .args(args)
            .current_dir(repo)
            .output()
            .expect("spawn git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

fn run(repo: &Path, args: &[&str]) -> Output {
    hermetic::canon()
        .args(args)
        .current_dir(repo)
        .env_remove("CANON_ROLE")
        .env_remove("CANON_ACTOR")
        .output()
        .expect("spawn canon binary")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn ok(repo: &Path, args: &[&str]) -> Output {
    let out = run(repo, args);
    assert!(out.status.success(), "{args:?}: {}", text(&out));
    out
}

fn json(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("stdout is not JSON ({e}): {}", text(o)))
}

fn code(o: &Output) -> String {
    json(o)["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn reason(o: &Output) -> String {
    json(o)["error"]["reason"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// The positions named in DELEGATION_INVALID warnings; settings are not request fields.
fn invalid_positions(doc: &Value) -> Vec<usize> {
    ["data", "meta"]
        .iter()
        .flat_map(|part| doc[*part]["warnings"].as_array().into_iter().flatten())
        .filter(|warning| warning["code"] == "DELEGATION_INVALID")
        .map(|warning| {
            assert!(warning.get("field").is_none(), "{warning}");
            warning["message"]
                .as_str()
                .expect("warning message")
                .split_once("entry ")
                .and_then(|(_, tail)| tail.split_once(':'))
                .expect("warning names the entry index")
                .0
                .parse()
                .expect("an index")
        })
        .collect()
}

fn brief() -> String {
    "# Change\n\n\
## Intent\n\nChange\n\nVisitors lose their cart when they switch devices.\n\n\
## Desired outcome\n\nA visitor who signs in sees the saved cart. ==**The cart follows the account.**==\n\n\
## User flow\n\n1. F1 The visitor sees the form → submits credentials → lands on the catalog. ==**Only a valid sign-in opens a session.**==\n\n\
## Step detail\n\n### F1 Submit\n\nThe server issues the session. ==**The password is never logged.**==\n\n\
## Acceptance\n\n- F1: valid credentials open the catalog and set a session cookie. ==**F1 is the happy path.**==\n\n\
## Questions and assumptions\n\nNone.\n\n\
## Out of scope\n\nSocial sign-in.\n"
        .to_string()
}

fn brief_path(repo: &Path, change: &str) -> PathBuf {
    repo.join(format!(".canon/changes/{change}/brief.md"))
}

fn read(repo: &Path, change: &str) -> String {
    std::fs::read_to_string(brief_path(repo, change)).unwrap()
}

const ENTRY: &str = "\ndelegation:\n  - approver: Ana\n    to: orchestrator\n    acts: [brief-approve]\n    requires: clean-plan-review\n";

/// A repo with the changes `a`, `b`, `c` (clean briefs); `entry` is appended to the policy, which a human then approves.
fn repo_with(entry: Option<&str>) -> TempDir {
    let dir = TempDir::new().unwrap();
    git_seed(dir.path());
    let r = dir.path();
    ok(r, &["init", "--no-harness", "--no-agents-md"]);
    ok(
        r,
        &[
            "subjects", "create", "--id", "s", "--domain", "dev", "--title", "S",
        ],
    );
    for change in ["a", "b", "c"] {
        ok(
            r,
            &[
                "changes",
                "create",
                "--id",
                change,
                "--subject",
                "s",
                "--title",
                change,
            ],
        );
        std::fs::write(brief_path(r, change), brief()).unwrap();
    }
    if let Some(entry) = entry {
        set_policy(r, entry);
    }
    dir
}

/// Replace the policy's `delegation:` with `entry` and approve the policy as a human.
fn set_policy(r: &Path, entry: &str) {
    write_policy(r, entry);
    ok(
        r,
        &["policy", "approve", "--approver", "Ana", "--note", "ok"],
    );
}

fn write_policy(r: &Path, entry: &str) {
    let path = r.join(".canon/policy.yaml");
    let current = std::fs::read_to_string(&path).unwrap();
    let base = current
        .split("\ndelegation:")
        .next()
        .unwrap()
        .trim_end()
        .to_string();
    std::fs::write(path, format!("{base}\n{entry}")).unwrap();
}

fn shown_digest(r: &Path, change: &str) -> String {
    json(&ok(r, &["briefs", "get", change, "--body", "--json"]))["data"]["digest"]
        .as_str()
        .unwrap()
        .to_string()
}

/// One plan review as `actor`; returns its stdout JSON.
fn plan_review(r: &Path, change: &str, actor: &str, round: &str, verdict: &str) -> Output {
    let digest = format!("{change}={}", shown_digest(r, change));
    run(
        r,
        &[
            "reviews",
            "brief",
            change,
            "--as",
            "reviewer",
            "--actor",
            actor,
            "--session",
            &format!("s-{actor}"),
            "--round",
            round,
            "--verdict",
            verdict,
            "--digest",
            &digest,
            "--json",
        ],
    )
}

fn review_id(o: &Output) -> String {
    assert!(o.status.success(), "{}", text(o));
    json(o)["data"]["reviewId"].as_str().unwrap().to_string()
}

fn finding(r: &Path, change: &str, review: &str, round: &str, seq: &str, severity: &str) -> Output {
    run(
        r,
        &[
            "findings",
            "create",
            "--change",
            change,
            "--review",
            review,
            "--severity",
            severity,
            "--round",
            round,
            "--seq",
            seq,
            "--actor",
            "rev-1",
            "--summary",
            "x",
            "--introduced-unknown",
            "--json",
        ],
    )
}

fn approve_delegated(r: &Path, changes: &[&str], role: &str, actor: &str) -> Output {
    let mut args = vec!["briefs", "approve"];
    args.extend(changes);
    args.extend(["--as", role, "--actor", actor, "--delegated", "--json"]);
    run(r, &args)
}

/// Every file under `dir`, path and bytes, in order: what a refused call must leave alone.
fn tree(dir: &Path) -> Files {
    fn walk(dir: &Path, out: &mut Files) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push((p.display().to_string(), std::fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, &mut out);
    out
}

/// The files a refused call leaves alone: the briefs, the policy approval and the ledger.
fn state(r: &Path) -> (Files, Vec<u8>, Files) {
    (
        tree(&r.join(".canon/changes")),
        std::fs::read(r.join(".canon/policy.approval.json")).unwrap_or_default(),
        tree(&r.join(".canon/ledger")),
    )
}

fn refused_with(r: &Path, changes: &[&str], role: &str, actor: &str, want: &str) {
    let before = state(r);
    let out = approve_delegated(r, changes, role, actor);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert_eq!(code(&out), "DELEGATION_REQUIRED", "{}", text(&out));
    assert_eq!(reason(&out), want, "{}", text(&out));
    let document = json(&out);
    match want {
        "NO_GRANT" => assert_eq!(document["error"]["field"], "/as", "{document}"),
        "SAME_ACTOR" => assert_eq!(document["error"]["field"], "/actor", "{document}"),
        _ => assert!(document["error"].get("field").is_none(), "{document}"),
    }
    assert_eq!(state(r), before, "a refused call writes nothing");
}

fn approved_line(r: &Path, change: &str) -> String {
    read(r, change)
        .lines()
        .find(|l| l.starts_with("Approved: "))
        .unwrap()
        .to_string()
}

// ── F1: the policy key ──

#[test]
fn f1_a_valid_entry_under_an_approved_policy_reaches_the_conditions_and_an_edit_unapproves_it() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    // The entry stands: the call gets as far as the conditions (no review yet).
    refused_with(r, &["a"], "orchestrator", "orch-1", "NO_REVIEW");
    // An edit to the policy after its approval: no authority, and the approval file is untouched.
    let approval = std::fs::read(r.join(".canon/policy.approval.json")).unwrap();
    write_policy(r, &format!("{ENTRY}# edited\n  - approver: Bo\n    to: planner\n    acts: [brief-approve]\n    requires: clean-plan-review\n"));
    refused_with(r, &["a"], "orchestrator", "orch-1", "POLICY_UNAPPROVED");
    assert_eq!(
        std::fs::read(r.join(".canon/policy.approval.json")).unwrap(),
        approval
    );
}

#[test]
fn f1_each_invalid_entry_is_a_warning_with_its_position_and_gives_no_grant() {
    let bad = [
        "  - approver: Ana\n    to: orchestrator\n    acts: [brief-approve]\n",
        "  - approver: Ana\n    to: orchestrator\n    acts: [brief-approve]\n    requires: clean-plan-review\n    extra: 1\n",
        "  - approver: Ana\n    to: orchestrator\n    acts: [policy-approve]\n    requires: clean-plan-review\n",
        "  - approver: Ana\n    to: boss\n    acts: [brief-approve]\n    requires: clean-plan-review\n",
        "  - approver: ''\n    to: orchestrator\n    acts: [brief-approve]\n    requires: clean-plan-review\n",
        "  - to: orchestrator\n    acts: [brief-approve]\n    requires: clean-plan-review\n",
    ];
    for entry in bad {
        let dir = repo_with(Some(&format!("delegation:\n{entry}")));
        let r = dir.path();
        let status = json(&ok(r, &["status", "--json"]));
        assert_eq!(invalid_positions(&status), vec![0], "{entry}: {status}");
        refused_with(r, &["a"], "orchestrator", "orch-1", "NO_GRANT");
    }
    // Two entries for one `to` and act are both invalid.
    let dup = format!("{}{}", ENTRY, &ENTRY["\ndelegation:\n".len() - 1..]);
    let dir = repo_with(Some(&dup));
    let status = json(&ok(dir.path(), &["status", "--json"]));
    assert_eq!(invalid_positions(&status), vec![0, 1]);
}

#[test]
fn f1_an_unapproved_or_changed_delegation_is_held_by_both_human_and_relayed_approvals() {
    let dir = repo_with(None);
    let r = dir.path();
    write_policy(r, ENTRY);
    let before = std::fs::read(r.join(".canon/policy.approval.json")).unwrap_or_default();
    let human = json(&ok(
        r,
        &[
            "briefs",
            "approve",
            "a",
            "--approver",
            "Ana",
            "--note",
            "Go.",
            "--json",
        ],
    ));
    assert_eq!(
        human["data"]["policyHeld"],
        serde_json::json!(["delegation"])
    );
    let digest = format!("b={}", shown_digest(r, "b"));
    let relayed = json(&ok(
        r,
        &[
            "briefs",
            "approve",
            "b",
            "--approver",
            "Ana",
            "--note",
            "Go.",
            "--relayed-via",
            "chat",
            "--actor",
            "agent-1",
            "--digest",
            &digest,
            "--as",
            "planner",
            "--json",
        ],
    ));
    assert_eq!(
        relayed["data"]["policyHeld"],
        serde_json::json!(["delegation"])
    );
    assert_eq!(
        std::fs::read(r.join(".canon/policy.approval.json")).unwrap_or_default(),
        before
    );
    ok(
        r,
        &["policy", "approve", "--approver", "Ana", "--note", "ok"],
    );
    refused_with(r, &["c"], "orchestrator", "orch-1", "NO_REVIEW");
}

#[test]
fn f1_the_init_policy_has_no_delegation_key_and_the_check_is_clean() {
    let dir = repo_with(None);
    let r = dir.path();
    let policy = std::fs::read_to_string(r.join(".canon/policy.yaml")).unwrap();
    assert!(
        policy.lines().all(|l| !l.starts_with("delegation:")),
        "the example is commented out"
    );
    let check = json(&ok(r, &["init-check", "--json"]));
    assert!(invalid_positions(&check).is_empty(), "{check}");
}

// ── F2 and F3: the plan review ──

#[test]
fn review_add_104_a_plan_review_is_a_review_record_bound_to_the_digest_and_a_repeat_is_unchanged() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let out = plan_review(r, "a", "rev-1", "1", "approve");
    assert!(out.status.success(), "{}", text(&out));
    let data = json(&out)["data"].clone();
    assert_eq!(data["round"], 1);
    assert_eq!(data["verdict"], "approve");
    assert_eq!(data["digest"].as_str().unwrap(), shown_digest(r, "a"));
    let id = data["reviewId"].as_str().unwrap().to_string();

    let found = json(&ok(
        r,
        &["query", "--kind", "review", "--change", "a", "--json"],
    ));
    let records = found["data"]["records"].as_array().unwrap();
    assert_eq!(records.len(), 1, "{found}");
    assert_eq!(records[0]["kind"], "review");
    assert_eq!(
        records[0]["plan"]["digest"].as_str().unwrap(),
        shown_digest(r, "a")
    );

    let again = plan_review(r, "a", "rev-1", "1", "approve");
    assert_eq!(json(&again)["data"]["reviewId"], id.as_str());
    assert_eq!(json(&again)["data"]["unchanged"], true, "{}", text(&again));

    // A finding can name the plan review.
    assert!(finding(r, "a", &id, "1", "1", "note").status.success());
}

#[test]
fn review_add_105_a_stale_or_ill_formed_digest_and_a_missing_or_closed_change_are_refused() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let args = |digest: &str| -> Vec<String> {
        [
            "reviews",
            "brief",
            "a",
            "--as",
            "reviewer",
            "--actor",
            "rev-1",
            "--session",
            "s1",
            "--round",
            "1",
            "--verdict",
            "approve",
            "--digest",
            digest,
            "--json",
        ]
        .iter()
        .map(ToString::to_string)
        .collect()
    };
    let call = |digest: &str| {
        let a = args(digest);
        let a: Vec<&str> = a.iter().map(String::as_str).collect();
        run(r, &a)
    };
    let before = tree(&r.join(".canon/ledger"));
    let stale = call(&format!("a=sha256:{}", "0".repeat(64)));
    assert_eq!(
        (stale.status.code(), code(&stale)),
        (Some(2), "RELAY_DIGEST_STALE".to_string()),
        "{}",
        text(&stale)
    );
    assert_eq!(tree(&r.join(".canon/ledger")), before);
    assert_eq!(code(&call("a=nonsense")), "INPUT_INVALID");
    let missing = run(
        r,
        &[
            "reviews",
            "brief",
            "a",
            "--as",
            "reviewer",
            "--actor",
            "rev-1",
            "--session",
            "s1",
            "--round",
            "1",
            "--verdict",
            "approve",
            "--json",
        ],
    );
    assert_eq!(code(&missing), "INPUT_INVALID");
    let none = run(
        r,
        &[
            "reviews",
            "brief",
            "nope",
            "--as",
            "reviewer",
            "--actor",
            "rev-1",
            "--session",
            "s1",
            "--round",
            "1",
            "--verdict",
            "approve",
            "--digest",
            &format!("nope=sha256:{}", "0".repeat(64)),
            "--json",
        ],
    );
    assert_eq!(code(&none), "BRIEF_NOT_FOUND", "{}", text(&none));
    ok(
        r,
        &[
            "changes",
            "drop",
            "c",
            "--reason",
            "x",
            "--ref",
            "chat",
            "--approver",
            "Ana",
        ],
    );
    let closed = plan_review(r, "c", "rev-1", "1", "approve");
    assert_eq!(code(&closed), "CHANGE_CONFLICT", "{}", text(&closed));
    assert_eq!(json(&closed)["error"]["reason"], "CLOSED");
}

#[test]
fn f3_only_the_review_of_the_current_digest_counts_and_a_fixed_round_one_finding_does_not_block_round_two(
) {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let first = review_id(&plan_review(r, "a", "rev-1", "1", "revise"));
    refused_with(r, &["a"], "orchestrator", "orch-1", "REVIEW_REVISE");
    assert!(finding(r, "a", &first, "1", "1", "blocker")
        .status
        .success());
    // The planner fixes the brief: round 1 no longer reads.
    std::fs::write(
        brief_path(r, "a"),
        brief().replace("Social sign-in.", "Social sign-in and SSO."),
    )
    .unwrap();
    refused_with(r, &["a"], "orchestrator", "orch-1", "NO_REVIEW");
    ok(
        r,
        &[
            "findings",
            "close",
            "a_1_1",
            "--disposition",
            "rejected",
            "--reason",
            "by design",
        ],
    );
    let second = plan_review(r, "a", "rev-2", "2", "approve");
    assert!(second.status.success(), "{}", text(&second));
    let out = approve_delegated(r, &["a"], "orchestrator", "orch-1");
    assert!(out.status.success(), "{}", text(&out));
}

// ── F4: the approval ──

#[test]
fn subject_lifecycle_61_two_changes_are_approved_in_one_call_and_a_repeat_changes_nothing() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let ids: Vec<String> = ["a", "b"]
        .iter()
        .map(|c| review_id(&plan_review(r, c, "rev-1", "1", "approve")))
        .collect();
    let approval = std::fs::read(r.join(".canon/policy.approval.json")).unwrap();
    let out = approve_delegated(r, &["a", "b"], "orchestrator", "orch-1");
    assert!(out.status.success(), "{}", text(&out));
    let doc = json(&out);
    let entries = doc["data"]["approvals"].as_array().unwrap();
    assert_eq!(entries.len(), 2, "{doc}");
    for (i, c) in ["a", "b"].iter().enumerate() {
        assert_eq!(
            entries[i]["delegation"]["reviewId"],
            ids[i].as_str(),
            "{doc}"
        );
        let line = approved_line(r, c);
        assert!(
            line.find("(delegated to").unwrap() < line.find("(brief ").unwrap(),
            "the marker comes before the digest: {line}"
        );
        let show = json(&ok(r, &["briefs", "get", c, "--json"]));
        assert_eq!(show["data"]["state"], "approved");
        assert_eq!(
            show["data"]["approval"]["delegation"]["reviewId"],
            ids[i].as_str()
        );
    }
    assert_eq!(
        std::fs::read(r.join(".canon/policy.approval.json")).unwrap(),
        approval
    );

    let before = state(r);
    let again = approve_delegated(r, &["a", "b"], "orchestrator", "orch-1");
    assert!(again.status.success(), "{}", text(&again));
    assert_eq!(state(r), before, "the repeat is unchanged");

    // An edit after the approval: the approval is stale.
    std::fs::write(brief_path(r, "a"), format!("{}x", read(r, "a"))).unwrap();
    let show = json(&ok(r, &["briefs", "get", "a", "--json"]));
    assert_ne!(show["data"]["state"], "approved");
}

#[test]
fn f4_the_human_options_with_delegated_and_a_missing_role_are_usage_and_write_nothing() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    review_id(&plan_review(r, "a", "rev-1", "1", "approve"));
    let before = state(r);
    let digest = format!("a={}", shown_digest(r, "a"));
    for extra in [
        vec!["--approver", "Ana"],
        vec!["--note", "x"],
        vec!["--relayed-via", "chat"],
        vec!["--digest", digest.as_str()],
    ] {
        let mut args = vec![
            "briefs",
            "approve",
            "a",
            "--as",
            "orchestrator",
            "--actor",
            "orch-1",
            "--delegated",
            "--json",
        ];
        args.extend(extra);
        let out = run(r, &args);
        assert_eq!(code(&out), "INPUT_INVALID", "{args:?}: {}", text(&out));
    }
    // `--actor` alone, with neither `--relayed-via` nor `--delegated`, is refused and nothing is written.
    let bare = run(
        r,
        &[
            "briefs",
            "approve",
            "a",
            "--approver",
            "Ana",
            "--note",
            "x",
            "--actor",
            "orch-1",
            "--json",
        ],
    );
    assert_eq!(
        (
            bare.status.code(),
            code(&bare),
            json(&bare)["error"]["field"].as_str().map(str::to_string)
        ),
        (Some(2), "INPUT_INVALID".to_string(), Some("/actor".into())),
        "{}",
        text(&bare)
    );
    let no_role = run(
        r,
        &[
            "briefs",
            "approve",
            "a",
            "--actor",
            "orch-1",
            "--delegated",
            "--json",
        ],
    );
    assert_eq!(code(&no_role), "INPUT_INVALID", "{}", text(&no_role));
    assert_eq!(json(&no_role)["error"]["field"], "/delegated");
    let no_actor = run(
        r,
        &[
            "briefs",
            "approve",
            "a",
            "--as",
            "orchestrator",
            "--delegated",
            "--json",
        ],
    );
    assert_eq!(code(&no_actor), "INPUT_INVALID", "{}", text(&no_actor));
    assert_eq!(json(&no_actor)["error"]["field"], "/delegated");
    assert_eq!(state(r), before);
}

// ── F5: the six reasons ──

#[test]
fn subject_lifecycle_62_each_unmet_condition_is_its_own_reason_and_writes_nothing() {
    // NO_GRANT: the entry is the orchestrator's.
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    refused_with(r, &["a"], "planner", "plan-1", "NO_GRANT");
    // NO_REVIEW, then SAME_ACTOR, then REVIEW_REVISE on another brief.
    refused_with(r, &["a"], "orchestrator", "orch-1", "NO_REVIEW");
    review_id(&plan_review(r, "a", "rev-1", "1", "approve"));
    refused_with(r, &["a"], "orchestrator", "rev-1", "SAME_ACTOR");
    review_id(&plan_review(r, "b", "rev-1", "1", "revise"));
    refused_with(r, &["b"], "orchestrator", "orch-1", "REVIEW_REVISE");
    // One id fine and one not: neither is written.
    refused_with(r, &["a", "b"], "orchestrator", "orch-1", "REVIEW_REVISE");
    // OPEN_BLOCKER: an approve review with two open blockers.
    let id = review_id(&plan_review(r, "c", "rev-1", "1", "approve"));
    assert!(finding(r, "c", &id, "1", "1", "blocker").status.success());
    assert!(finding(r, "c", &id, "1", "2", "blocker").status.success());
    let before = state(r);
    let out = approve_delegated(r, &["c"], "orchestrator", "orch-1");
    assert_eq!(
        (out.status.code(), reason(&out)),
        (Some(2), "OPEN_BLOCKER".to_string()),
        "{}",
        text(&out)
    );
    let document = json(&out);
    assert!(document["error"].get("field").is_none(), "{document}");
    let details = document["error"]["details"].as_array().unwrap();
    assert_eq!(details.len(), 2, "{document}");
    for (detail, id) in details.iter().zip(["c_1_1", "c_1_2"]) {
        assert!(detail.get("field").is_none(), "{detail}");
        assert!(detail["message"].as_str().unwrap().contains(id), "{detail}");
    }
    assert_eq!(state(r), before);
}

#[test]
fn f5_policy_unapproved_and_a_brief_check_blocker_come_in_their_order() {
    let dir = repo_with(None);
    let r = dir.path();
    write_policy(r, ENTRY);
    refused_with(r, &["a"], "orchestrator", "orch-1", "POLICY_UNAPPROVED");
    // A brief with a blocker is BRIEF_INVALID before any delegation condition.
    ok(
        r,
        &[
            "changes",
            "create",
            "--id",
            "d",
            "--subject",
            "s",
            "--title",
            "d",
        ],
    );
    let out = approve_delegated(r, &["d"], "orchestrator", "orch-1");
    assert_eq!(code(&out), "BRIEF_INVALID", "{}", text(&out));
    let listed = json(&ok(r, &["schema", "--errors", "--json"]));
    assert!(
        listed["data"]["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["code"] == "DELEGATION_REQUIRED"),
        "the code is registered"
    );
    let entry = json(&ok(
        r,
        &["schema", "--error", "DELEGATION_REQUIRED", "--json"],
    ))["data"]["error"]
        .clone();
    let mut reasons: Vec<&str> = entry["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["reason"].as_str().unwrap())
        .collect();
    reasons.sort();
    assert_eq!(
        reasons,
        vec![
            "NO_GRANT",
            "NO_REVIEW",
            "OPEN_BLOCKER",
            "POLICY_UNAPPROVED",
            "REVIEW_REVISE",
            "SAME_ACTOR"
        ]
    );
}

// ── F6: finding it ──

#[test]
fn f6_the_schema_names_the_option_the_command_and_the_word() {
    let dir = repo_with(None);
    let r = dir.path();
    let approve = json(&ok(r, &["schema", "briefs.approve", "--json"]));
    let options = approve["data"]["arguments"].as_array().unwrap();
    let delegated = options
        .iter()
        .find(|o| o["name"] == "delegated")
        .unwrap_or_else(|| panic!("{approve}"));
    assert!(delegated["help"].as_str().unwrap().contains("delegation"));
    let all = ok(r, &["schema", "--json"]);
    assert!(String::from_utf8_lossy(&all.stdout).contains("delegation"));
    for (role, operation) in [
        ("orchestrator", "briefs.approve"),
        ("reviewer", "reviews.brief"),
    ] {
        let summary = json(&ok(r, &["schema", "--as", role, "--json"]));
        assert!(
            summary["data"]["operations"]
                .as_array()
                .expect("operation summaries")
                .iter()
                .any(|node| node["operation"] == operation),
            "{summary}"
        );
    }
    let guide =
        String::from_utf8_lossy(&ok(r, &["skills", "get", "canon", "--full"]).stdout).to_string();
    assert!(guide.contains("--delegated") && guide.contains("reviews brief"));
}

fn next_steps(r: &Path, role: &str) -> Vec<Value> {
    json(&ok(r, &["status", "--as", role, "--json"]))["meta"]["next"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn mentions(steps: &[Value], role: &str, operation: &str, delegated: bool) -> bool {
    steps.iter().any(|s| {
        s["x-canon"]["role"] == role
            && s["operation"] == operation
            && (!delegated || s["arguments"]["delegated"] == true)
    })
}

#[test]
fn f6_status_names_the_delegated_steps_only_with_an_entry_and_the_denied_hint_names_the_call() {
    let plain = repo_with(None);
    for role in ["orchestrator", "reviewer", "planner"] {
        let steps = next_steps(plain.path(), role);
        assert!(
            !mentions(&steps, "orchestrator", "briefs.approve", true)
                && !mentions(&steps, "reviewer", "briefs.get", false),
            "{role}: {steps:?}"
        );
    }
    let denied = run(
        plain.path(),
        &[
            "briefs",
            "approve",
            "a",
            "--as",
            "orchestrator",
            "--approver",
            "Ana",
            "--note",
            "x",
            "--json",
        ],
    );
    assert_eq!(code(&denied), "ACTOR_DENIED");
    assert!(!text(&denied).contains("--delegated"));

    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let steps = next_steps(r, "reviewer");
    assert!(
        steps.iter().any(|step| step["operation"] == "briefs.get"
            && step["arguments"]["body"] == true
            && step["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("canon reviews brief"))),
        "no review yet: {steps:?}"
    );
    review_id(&plan_review(r, "a", "rev-1", "1", "approve"));
    assert!(mentions(
        &next_steps(r, "orchestrator"),
        "orchestrator",
        "briefs.approve",
        true
    ));
    let denied = run(
        r,
        &[
            "briefs",
            "approve",
            "a",
            "--as",
            "orchestrator",
            "--approver",
            "Ana",
            "--note",
            "x",
            "--json",
        ],
    );
    assert_eq!(code(&denied), "ACTOR_DENIED");
    assert!(text(&denied).contains("--delegated"));
}

// ── F7: reading it later ──

#[test]
fn f7_a_delegated_approval_shows_as_delegation_and_withdrawing_the_entry_refuses_the_next_one() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    review_id(&plan_review(r, "a", "rev-1", "1", "approve"));
    assert!(approve_delegated(r, &["a"], "orchestrator", "orch-1")
        .status
        .success());
    let line = approved_line(r, "a");

    let show = json(&ok(r, &["briefs", "get", "a", "--json"]));
    assert!(
        show["data"]["approval"]["delegation"].is_object()
            && show["data"]["approval"]["relay"].is_null(),
        "{show}"
    );
    let status = json(&ok(r, &["status", "--json"]));
    assert!(status.to_string().contains("\"delegation\""), "{status}");

    // Withdraw: the entry goes, the human approves the policy; the next change has no grant and the old line still reads.
    set_policy(r, "");
    review_id(&plan_review(r, "b", "rev-1", "1", "approve"));
    refused_with(r, &["b"], "orchestrator", "orch-1", "NO_GRANT");
    assert_eq!(approved_line(r, "a"), line);
    let show = json(&ok(r, &["briefs", "get", "a", "--json"]));
    assert_eq!(show["data"]["state"], "approved");
}

#[test]
fn f2_an_uppercase_hex_digest_is_stored_canonical_and_the_review_is_accepted_by_the_approval() {
    let dir = repo_with(Some(ENTRY));
    let r = dir.path();
    let shown = shown_digest(r, "a");
    let (prefix, hex) = shown.split_at("sha256:".len());
    let upper = format!("a={prefix}{}", hex.to_uppercase());
    let out = run(
        r,
        &[
            "reviews",
            "brief",
            "a",
            "--as",
            "reviewer",
            "--actor",
            "rev-1",
            "--session",
            "s-rev-1",
            "--round",
            "1",
            "--verdict",
            "approve",
            "--digest",
            &upper,
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        json(&out)["data"]["digest"].as_str().unwrap(),
        shown,
        "the report names the canonical digest"
    );
    let found = json(&ok(
        r,
        &["query", "--kind", "review", "--change", "a", "--json"],
    ));
    assert_eq!(
        found["data"]["records"][0]["plan"]["digest"]
            .as_str()
            .unwrap(),
        shown,
        "the record stores the canonical digest"
    );
    let approved = approve_delegated(r, &["a"], "orchestrator", "orch-1");
    assert!(approved.status.success(), "{}", text(&approved));
}
