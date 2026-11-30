//! `canon schema <command>` carries one `example` per leaf command (0.21 D5),
//! and every example runs: in a scratch repo with one subject, change,
//! scenario and finding, it exits 0 or refuses with a code its command
//! documents. The examples that cannot exit 0 there are named below with the
//! state they need, so an example that rots (or starts to work) fails here.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

/// Examples that do not run to success in the scratch repo, and the state they
/// need. Each must refuse with a code the command documents; one that exits 0
/// must leave this list.
const NEEDS_STATE: &[(&str, &str)] = &[
    ("adapter authorize", "a provider's adapter response file"),
    ("adapter validate", "a provider's adapter response file"),
    ("artifacts move", "a canon.yaml with an s3 tier named cold: the scratch repo has none, so the target is refused"),
    ("brief approve", "a brief with no blockers (the scaffolded one is a template to fill in)"),
    ("brief check", "a finished brief: the scaffolded one has blocker findings, which exit 2 by contract"),
    ("change reopen", "a deferred change: the scratch repo's add-login was never closed, so the reopen is refused (CHANGE_CONFLICT, NOT_DEFERRED)"),
    ("context-pack add", "a context manifest file"),
    ("context-pack show", "a context pack made by `context-pack add`"),
    ("context-pack verify", "a context pack made by `context-pack add`"),
    ("divergence accept", "a scenario whose latest evidence is divergent, attested by another actor and session"),
    ("dispatch end", "a run opened by `dispatch begin`, whose run id this one closes"),
    ("gate check", "a repo that passes the gate: the scratch repo has unattested scenarios, which exit 1 by contract"),
    ("task done", "a plan corpus with the task row"),
    ("strategy approval-payload", "a strategy and its evaluation file"),
    ("strategy promote", "a strategy in the strategy store"),
    ("strategy rollback", "a strategy, and a human's signed approval"),
    ("plugin sync", "an installed plugin"),
    ("prompt add", "a prompt bundle manifest file"),
    ("prompt show", "a registered prompt bundle"),
    ("report check", "a written report: `canon report build` creates .canon/REPORT.md, and a missing one is stale"),
    ("review brief", "the digest `canon brief show <change> --body` prints for the brief as it is now: the example's is a stale one (RELAY_DIGEST_STALE)"),
    ("review change", "a chore change: the scratch repo's add-login is a feature, and a feature is reviewed per scenario"),
];

/// Examples that are not run at all.
const SKIPPED: &[(&str, &str)] = &[("dashboard", "binds a port and serves until the process is stopped")];

fn canon(dir: &Path, home: &Path, args: &[String]) -> Output {
    hermetic::canon().args(args).current_dir(dir).env("CANON_ACTOR", "schema-examples").env("HOME", home).env("CANON_SKILLS_SOURCE", concat!(env!("CARGO_MANIFEST_DIR"), "/../../canon/skills")).output().expect("spawn canon binary")
}

fn ok(dir: &Path, home: &Path, args: &[&str]) {
    let out = canon(dir, home, &args.iter().map(std::string::ToString::to_string).collect::<Vec<_>>());
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A repo with the story every example tells: subject `demo`, change
/// `add-login`, scenario `auth.login.01` of spec root `root`, and finding 1.
fn fixture(home: &Path) -> TempDir {
    let dir = TempDir::new().unwrap();
    let repo = dir.path();
    for args in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "t"], &["config", "user.email", "t@example.com"], &["commit", "-q", "--allow-empty", "-m", "x"]] {
        let out = Command::new("git").args(args).current_dir(repo).output().expect("spawn git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    ok(repo, home, &["init", "--no-harness"]);
    ok(repo, home, &["subject", "new", "demo", "--domain", "dev", "--title", "Demo"]);
    ok(repo, home, &["change", "new", "add-login", "--subject", "demo", "--title", "Add login"]);
    ok(repo, home, &["feature", "new", "auth.login", "--title", "Login"]);
    ok(repo, home, &["scenario", "new", "auth.login.01", "--title", "Sign in", "--feature", ".canon/specs/kind=feature/area=auth/login.feature"]);
    ok(repo, home, &["inventory", "sync"]);
    ok(repo, home, &["finding", "add", "--change", "add-login", "--round", "1", "--seq", "1", "--severity", "note", "--actor", "bob", "--summary", "Naming nit"]);
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Splits a shell-like example into arguments: whitespace separates, double
/// quotes group.
fn words(line: &str) -> Vec<String> {
    let (mut out, mut current, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut current));
                    any = false;
                }
            }
            c => {
                current.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(current);
    }
    out
}

fn schema(dir: &Path, home: &Path, args: &[&str]) -> Value {
    let mut argv: Vec<String> = vec!["schema".into()];
    argv.extend(args.iter().map(std::string::ToString::to_string));
    argv.push("--json".into());
    let out = canon(dir, home, &argv);
    serde_json::from_slice::<Value>(&out.stdout).unwrap_or_else(|e| panic!("{argv:?}: {e}"))["data"].clone()
}

#[test]
fn every_leaf_has_an_example_and_it_runs_in_a_scratch_repo() {
    let home = TempDir::new().unwrap();
    let base = fixture(home.path());
    let listing = schema(base.path(), home.path(), &[]);
    let leaves: Vec<String> = listing["commands"].as_array().unwrap().iter().filter(|c| c["kind"] != "group").map(|c| c["command"].as_str().unwrap().to_string()).collect();
    assert!(leaves.len() > 60, "{leaves:?}");
    for (name, _) in NEEDS_STATE.iter().chain(SKIPPED) {
        assert!(leaves.iter().any(|l| l == name), "`{name}` is not a command");
    }

    let model = canon_cli::spec::model()["commands"].as_array().expect("the model's commands").clone();
    let mut problems = Vec::new();
    for leaf in &leaves {
        let path: Vec<&str> = leaf.split(' ').collect();
        let detail = schema(base.path(), home.path(), &path);
        let Some(example) = detail["examples"][0].as_str() else {
            problems.push(format!("{leaf}: `canon schema {leaf}` has no example"));
            continue;
        };
        if !example.starts_with(&format!("canon {leaf}")) {
            problems.push(format!("{leaf}: the example does not invoke it: {example}"));
            continue;
        }
        if SKIPPED.iter().any(|(name, _)| name == leaf) {
            continue;
        }

        // Each example runs on its own copy, so none depends on another's writes.
        let scratch = TempDir::new().unwrap();
        let mut cwd = scratch.path().join("repo");
        copy_dir(base.path(), &cwd);
        if leaf.as_str() == "init" {
            cwd = scratch.path().join("fresh");
            std::fs::create_dir_all(&cwd).unwrap();
        }
        let mut argv = words(example);
        argv.remove(0);
        assert_eq!(argv.last().map(String::as_str), Some("--json"), "{leaf}: an example ends with --json");
        let out = canon(&cwd, home.path(), &argv);
        let code = out.status.code();
        // D3: every leaf's `--json` stdout is one envelope naming the leaf, and stderr stays empty.
        match serde_json::from_slice::<Value>(&out.stdout) {
            Ok(document) => {
                if !document["ok"].is_boolean() {
                    problems.push(format!("{leaf}: the document has no boolean `ok`: {document}"));
                }
                if document["meta"]["command"].as_str() != Some(leaf.as_str()) {
                    problems.push(format!("{leaf}: meta.command is {}", document["meta"]["command"]));
                }
                if document["ok"].as_bool() == Some(true) && code != Some(0) || document["ok"].as_bool() == Some(false) && code == Some(0) {
                    problems.push(format!("{leaf}: ok={} but exit {code:?}", document["ok"]));
                }
            }
            Err(e) => problems.push(format!("{leaf}: stdout is not one JSON document ({e}): {}", String::from_utf8_lossy(&out.stdout))),
        }
        if !out.stderr.is_empty() {
            problems.push(format!("{leaf}: stderr is not empty in JSON mode: {}", String::from_utf8_lossy(&out.stderr)));
        }
        let needs = NEEDS_STATE.iter().find(|(name, _)| name == leaf);
        match (code, needs) {
            (Some(0), None) => {}
            (Some(0), Some((_, state))) => problems.push(format!("{leaf}: now exits 0; drop it from NEEDS_STATE ({state})")),
            (Some(code), Some(_)) => {
                let body: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
                let error = body["error"]["code"].as_str().unwrap_or_default();
                // The command's declared codes: the model lists every one, the 1.4 document omits the implied ones.
                let declared = model.iter().find(|doc| doc["command"] == leaf.as_str()).expect("the model has the command");
                let codes: Vec<&str> = declared["errors"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect();
                let exit_of_error = canon_cli::cli_error::all_codes().iter().find(|info| info.code == error).map(|info| i64::from(info.exit));
                if error == "USAGE" || !codes.contains(&error) || exit_of_error != Some(i64::from(code)) {
                    problems.push(format!("{leaf}: exit {code} with `{error}` is not a documented refusal (codes {codes:?}): {example}"));
                }
            }
            (code, _) => problems.push(format!("{leaf}: `{example}` exited {code:?}: {}", String::from_utf8_lossy(&out.stdout))),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
