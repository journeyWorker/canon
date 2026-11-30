//! The `--json` contract (0.20 D2), against the built binary and over every
//! leaf command `canon schema` lists: each one accepts `--json`, writes
//! exactly one JSON value to stdout (a refusal counts), and a non-zero exit
//! carries a registered `error.code`.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Output;

use serde_json::Value;
use tempfile::TempDir;

/// Leaf commands the sweep does not run, and why. A new leaf must either run
/// or be named here.
const SKIPPED: &[(&str, &str)] = &[("dashboard", "binds a port and serves until the process is stopped")];

const ULID: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn canon(dir: &Path, args: &[String]) -> Output {
    hermetic::canon().args(args).current_dir(dir).env("CANON_ACTOR", "json-contract").output().expect("spawn canon binary")
}

fn run(dir: &Path, args: &[&str]) -> Output {
    canon(dir, &args.iter().map(std::string::ToString::to_string).collect::<Vec<_>>())
}

fn ok(dir: &Path, args: &[&str]) {
    let out = run(dir, args);
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A repo with a subject and a change, so the write commands have something
/// to act on and the read commands something to read.
fn scratch_repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    let repo = dir.path();
    ok(repo, &["init", "--no-harness"]);
    ok(repo, &["subject", "new", "demo", "--domain", "dev", "--title", "Demo"]);
    ok(repo, &["change", "new", "add-login", "--subject", "demo", "--title", "Add login"]);
    ok(repo, &["feature", "new", "auth.login", "--title", "Login"]);
    ok(repo, &["scenario", "new", "auth.login.01", "--title", "Sign in", "--feature", ".canon/specs/kind=feature/area=auth/login.feature"]);
    dir
}

/// The value a required argument gets: by command first, then by name.
fn value_for(command: &str, name: &str, regime: &str) -> String {
    let by_command: BTreeMap<(&str, &str), &str> = BTreeMap::from([
                (("export", "kind"), "evidence"),
        (("review brief", "verdict"), "approve"),
        (("query", "kind"), "evidence"),
        (("purge", "kind"), "session"),
        (("change new", "slug"), "another-change"),
        (("dispatch end", "run-outcome"), "succeeded"),
        (("subject new", "subject"), "demo-two"),
        (("subject show", "subject"), "demo"),
        (("subject move", "subject"), "demo"),
        (("subject move", "to"), "specced"),
        (("evidence audit", "audit-result"), "confirmed"),
        (("subject adopt", "subject"), "demo"),
        (("subject unadopt", "subject"), "demo"),
        (("skills show", "name"), "canon"),
        (("context-pack show", "pack"), "sha256:0000000000000000000000000000000000000000000000000000000000000000"),
        (("context-pack verify", "pack"), "sha256:0000000000000000000000000000000000000000000000000000000000000000"),
    ]);
    if let Some(value) = by_command.get(&(command, name)) {
        return value.to_string();
    }
    match name {
        "repo" => ".",
        "response" => "response.json",
        "approver" | "actor" => "alice",
        "note" | "summary" | "reason" | "title" | "name" => "text",
        "slug" | "change" => "add-login",
        "subject" => "demo",
        "domain" => "dev",
        "manifest" | "evaluation" | "signature-file" => "missing.json",
        "id" => "sha256:00",
        "role" => "reviewer",
        "regime" => regime,
        "run" | "strategy" => ULID,
        "bundle" => "demo@v1",
        "evaluator-digest" => SHA,
        "status" => "ok",
        "project-id" => "app-a",
        "scenario" => "auth.login.01",
        "sha" | "artifact-sha" => SHA,
        "pin" => "abc123",
        "expiry" | "approved-at" | "approval-at" | "before" => "2030-01-01T00:00:00Z",
        "ref" => "npm test",
        "round" | "seq" => "1",
        "severity" => "should-fix",
        "version" => "v1",
        "disposition" => "fixed",
        "root" => ".canon/specs",
        "task" => "add-login#1",
        "plugin" => "no-such-plugin",
        "hash" => "abcdef012345",
        "digest" => "add-login=sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "area" => "area",
        "surface" => "auth.login",
        "tag" => "auth.login.02",
        "shell" => "zsh",
        _ => "x",
    }
    .to_string()
}

/// Flags that keep a command's invocation local to the scratch directory.
fn extra_args(command: &str, scratch: &Path) -> Vec<String> {
    let path = |p: &str| scratch.join(p).display().to_string();
    match command {
        "init" => vec!["--repo".into(), path("fresh"), "--no-harness".into()],
        // The human's answer, or `--delegated`: `--approver` and `--note` are no longer required by the parser (0.46).
        "brief approve" => vec!["--approver".into(), "Ana".into(), "--note".into(), "Go.".into()],
        "demo init" => vec!["--repo".into(), path("demo")],
        // `--role` is optional in the schema (a declared role supplies it), but the sweep declares none.
        "divergence accept" | "divergence add" | "divergence defer" | "divergence resolve" | "dispatch begin" | "evidence audit" | "review scenario" | "review change" => vec!["--role".into(), "reviewer".into()],
        "evidence add" => vec!["--role".into(), "reviewer".into(), "--class".into(), "test-run".into(), "--ref".into(), "npm test".into()],
        // The scope of a retrieval: without one the call is a usage error, not a command run.
        "retrieve" => vec!["--domain".into(), "dev".into()],
        "skills install" | "skills check" | "skills doctor" => vec!["--repo".into(), path("skills-target"), "--skills-source".into(), path("no-skills-source")],
        _ => Vec::new(),
    }
}

/// The sets of options exactly one of which is required, for the command `path`.
fn required_one_of(path: &str) -> Vec<Vec<String>> {
    let mut root = canon_cli::cli::command();
    root.build();
    let node = path.split(' ').fold(&root, |cmd, word| cmd.find_subcommand(word).expect("a command of the tree"));
    let rules: Vec<atip::doc::ConstraintDoc> = canon_cli::arg_rules::rules_of(node, path).iter().map(atip::constraint::Rule::doc).collect();
    atip::project::Relations::from_constraints(&rules).required_one_of
}

#[test]
fn every_leaf_command_answers_json_with_one_document_and_a_coded_error() {
    let repo = scratch_repo();
    let listing = run(repo.path(), &["schema", "--json"]);
    let listing: Value = serde_json::from_slice(&listing.stdout).expect("schema lists the leaves");
    let leaves: Vec<String> = listing["data"]["commands"].as_array().unwrap().iter().filter(|c| c["kind"] != "group").map(|c| c["command"].as_str().unwrap().to_string()).collect();
    assert!(!leaves.is_empty(), "{leaves:?}");

    let regime = String::from_utf8(run(repo.path(), &["regime", "show", "--role-segment", "reviewer", "--repo-name", "r", "--area", "a", "--hash", "abcdef012345"]).stdout).unwrap().trim().to_string();
    let registry: Vec<&str> = canon_cli::cli_error::all_codes().iter().map(|info| info.code).collect();
    let skipped: Vec<&str> = SKIPPED.iter().map(|(command, _)| *command).collect();
    let model = canon_cli::spec::model()["commands"].as_array().expect("the model's commands").clone();
    let mut problems = Vec::new();
    let mut usage = Vec::new();

    for leaf in &leaves {
        let mut schema_args = vec!["schema".to_string()];
        schema_args.extend(leaf.split(' ').map(str::to_string));
        schema_args.push("--json".to_string());
        let answered: Value = serde_json::from_slice(&canon(repo.path(), &schema_args).stdout).unwrap();
        assert_eq!(answered["data"]["kind"], "command", "{leaf}");
        // What the command declares (every option, `--json` included): the 1.4 document leaves the implied options out.
        let schema = model.iter().find(|doc| doc["command"] == leaf.as_str()).expect("the model has the command").clone();
        let has = |name: &str| schema["options"].as_array().unwrap().iter().any(|o| o["name"] == name);
        if !has("json") {
            problems.push(format!("{leaf}: does not accept --json"));
            continue;
        }
        if skipped.contains(&leaf.as_str()) {
            continue;
        }

        let mut args: Vec<String> = leaf.split(' ').map(str::to_string).collect();
        for positional in schema["operands"].as_array().unwrap().iter().filter(|a| a["required"] == true) {
            args.push(value_for(leaf, positional["name"].as_str().unwrap(), &regime));
        }
        for option in schema["options"].as_array().unwrap().iter().filter(|o| o["required"] == true && o["name"] != "json") {
            let name = option["name"].as_str().unwrap();
            args.push(format!("--{name}"));
            if !matches!(option["valueType"].as_str(), Some("switch" | "count")) {
                args.push(value_for(leaf, name, &regime));
            }
        }
        args.extend(extra_args(leaf, repo.path()));
        // One member of each group of which exactly one is required, unless the call already gives one.
        for group in &required_one_of(leaf) {
            if group.iter().any(|name| args.contains(&format!("--{name}"))) {
                continue;
            }
            args.push(format!("--{}", group[0]));
            args.push(value_for(leaf, &group[0], &regime));
        }
        args.push("--json".to_string());

        let out = canon(repo.path(), &args);
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let body: Value = match serde_json::from_slice(&out.stdout) {
            Ok(body) => body,
            Err(e) => {
                problems.push(format!("{args:?}: stdout is not exactly one JSON value ({e}): {stdout:?}"));
                continue;
            }
        };
        if out.status.success() {
            continue;
        }
        match body["error"]["code"].as_str() {
            Some("USAGE") => usage.push(leaf.clone()),
            Some(code) if registry.contains(&code) => {}
            other => problems.push(format!("{args:?}: exit {:?} without a registered error.code ({other:?}): {stdout}", out.status.code())),
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
    // A usage error means the sweep built the wrong command line, not that the
    // command was exercised; none may hide behind it.
    assert!(usage.is_empty(), "the sweep's arguments are wrong for: {usage:?}");
}

#[test]
fn gate_check_reports_its_violations_as_json_and_keeps_its_exit_code() {
    let repo = scratch_repo();
    let out = run(repo.path(), &["gate", "check", "--json"]);
    let body: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
    assert_eq!(out.status.code(), Some(1), "{body}");
    assert_eq!(body["error"]["code"], "GATE_CHECK_FAILED");
    assert_eq!(body["meta"]["command"], "gate check");
    let violations = body["data"]["violations"].as_array().expect("violations[]");
    assert!(!violations.is_empty(), "{body}");
    for violation in violations {
        assert!(violation["class"].is_string() && violation["subject"].is_string() && violation["message"].is_string(), "{violation}");
    }
    assert!(body["data"]["advisories"].is_array());
    assert_eq!(body["data"]["clean"], false);
    // The human form still prints the report on stdout and exits the same way.
    let human = run(repo.path(), &["gate", "check"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(!human.stdout.is_empty());
}

#[test]
fn a_clean_gate_is_data_with_exit_zero() {
    let dir = TempDir::new().unwrap();
    ok(dir.path(), &["init", "--no-harness"]);
    ok(dir.path(), &["subject", "new", "demo", "--domain", "dev", "--title", "Demo"]);
    let out = run(dir.path(), &["gate", "check", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let body: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(body["data"]["clean"], true);
    assert_eq!(body["data"]["violations"].as_array().unwrap().len(), 0);
    assert_eq!(body["meta"]["command"], "gate check");
    assert_eq!(body["meta"]["coverage"]["subjects"], 1, "the gate says what it examined: {body}");
}

#[test]
fn progress_and_refresh_notices_stay_off_stdout_in_json_mode() {
    let repo = scratch_repo();
    // `scenario new` and `inventory sync` both narrate in human mode.
    let out = run(repo.path(), &["scenario", "new", "auth.login.02", "--title", "Sign out", "--feature", ".canon/specs/kind=feature/area=auth/login.feature", "--json"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let body: Value = serde_json::from_slice(&out.stdout).expect("one document");
    assert_eq!(body["data"]["scenarioId"], "auth.login.02");
    assert!(out.stderr.is_empty(), "JSON mode writes nothing to stderr: {}", String::from_utf8_lossy(&out.stderr));
    let human = run(repo.path(), &["scenario", "new", "auth.login.03", "--title", "Sign off", "--feature", ".canon/specs/kind=feature/area=auth/login.feature"]);
    assert!(String::from_utf8_lossy(&human.stdout).contains("@auth.login.03") || String::from_utf8_lossy(&human.stderr).contains("@auth.login.03"), "human mode still narrates");

    let out = run(repo.path(), &["inventory", "sync", "--json"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let body: Value = serde_json::from_slice(&out.stdout).expect("one document");
    assert_eq!(body["data"]["clean"], true);
    assert_eq!(body["meta"]["command"], "inventory sync");
}

#[test]
fn a_failing_format_check_is_an_error_with_the_violations_as_data() {
    let dir = TempDir::new().unwrap();
    ok(dir.path(), &["init", "--no-harness"]);
    std::fs::create_dir_all(dir.path().join("corpus/kind=feature")).unwrap();
    std::fs::write(dir.path().join("corpus/kind=feature/bad.feature"), "Feature: no provenance\n  Scenario: s\n    Given x\n").unwrap();
    let out = run(dir.path(), &["format", "corpus", "--json"]);
    let body: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(1), "{body}");
    assert_eq!(body["error"]["code"], "FORMAT_CHECK_FAILED");
    assert!(!body["data"]["violations"].as_array().unwrap().is_empty(), "{body}");
}
