//! `canon-0-47-storage-local-mode` F8, scenarios `dispatch.manifest.33` and `.34`: the close lock of `canon dispatch end` is an OS lock on
//! `<run_id>.json.lock`, so a file nobody holds blocks nothing, a held lock refuses the close and leaves the manifest as it was, a holder
//! killed outright lets go, and two closes together close once. The holder is a real other process (this test binary run again), never a
//! file written to look like a lock.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;

const HOLD_ENV: &str = "CANON_TEST_HOLD_CLOSE_LOCK";
const REGIME: &str = "dev/canon/join-spine/9c93d024b1a2";

fn canon(dir: &Path, args: &[&str]) -> Output {
    hermetic::canon()
        .args(args)
        .arg("--json")
        .current_dir(dir)
        .output()
        .expect("spawn canon")
}

fn body(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "not one JSON document ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

/// A repo `canon init`ed on a commit with one run begun; the run id and the paths of its manifest and close lock.
fn repo_with_run() -> (TempDir, String, PathBuf, PathBuf) {
    let dir = TempDir::new().unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "t"],
        &["config", "user.email", "t@example.com"],
        &["commit", "-q", "--allow-empty", "-m", "x"],
    ] {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(out.status.success());
    }
    assert_eq!(
        canon(dir.path(), &["init", "--no-harness"]).status.code(),
        Some(0)
    );
    let begun = canon(
        dir.path(),
        &["runs", "create", "--role", "dev", "--regime", REGIME],
    );
    assert_eq!(
        begun.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&begun.stdout)
    );
    let run_id = body(&begun)["data"]["runId"]
        .as_str()
        .expect("a run id")
        .to_string();
    let manifest = dir
        .path()
        .join(".canon/dispatch")
        .join(format!("{run_id}.json"));
    let lock = manifest.with_extension("json.lock");
    (dir, run_id, manifest, lock)
}

fn end(dir: &Path, run_id: &str, outcome: &str) -> Output {
    canon(dir, &["runs", "end", run_id, "--run-outcome", outcome])
}

/// The process that holds the OS lock of `lock` until it is killed: this test binary again, which runs only [`hold_helper`].
fn spawn_holder(lock: &Path) -> Child {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "hold_helper",
            "--nocapture",
            "--test-threads",
            "1",
        ])
        .env(HOLD_ENV, lock)
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn the holder");
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    loop {
        let line = lines
            .next()
            .expect("the holder says it holds the lock")
            .unwrap();
        if line.ends_with("HELD") {
            break;
        }
    }
    child
}

/// Not a test: when `CANON_TEST_HOLD_CLOSE_LOCK` names a file this takes its OS lock, says so and waits to be killed.
#[test]
fn hold_helper() {
    let Some(path) = std::env::var_os(HOLD_ENV) else {
        return;
    };
    let _lock =
        canon_store::file_lock::FileLock::acquire(Path::new(&path), std::time::Duration::ZERO)
            .expect("take the lock");
    println!("HELD");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

/// dispatch.manifest.33: a lock file nobody holds blocks nothing, and neither does one whose holder was killed; the close records its status
/// and `ended_at`, and no lock file is left.
#[test]
fn dispatch_manifest_33_a_lock_file_nobody_holds_does_not_block_the_close() {
    let (dir, run_id, manifest, lock) = repo_with_run();
    std::fs::write(&lock, b"").unwrap();
    let out = end(dir.path(), &run_id, "succeeded");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let run: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(run["status"], "succeeded", "{run}");
    assert!(run["ended_at"].is_string(), "{run}");
    assert!(!lock.exists(), "the close removes the file it locked");

    let (dir, run_id, manifest, lock) = repo_with_run();
    let mut holder = spawn_holder(&lock);
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(lock.exists(), "the killed holder left its file");
    let out = end(dir.path(), &run_id, "failed");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let run: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(run["status"], "failed", "{run}");
    assert!(!lock.exists());
}

/// dispatch.manifest.34: while another process holds the lock the close is `DISPATCH_RUN_UNAVAILABLE` (exit 2, retryable) and the manifest keeps
/// its bytes; two closes started together close once, and the manifest keeps the first close's status and `ended_at`.
#[test]
fn dispatch_manifest_34_a_held_lock_refuses_the_close_and_two_closes_together_close_once() {
    let (dir, run_id, manifest, lock) = repo_with_run();
    let before = std::fs::read(&manifest).unwrap();
    let mut holder = spawn_holder(&lock);
    let out = end(dir.path(), &run_id, "succeeded");
    let doc = body(&out);
    assert_eq!(
        (
            out.status.code(),
            doc["error"]["code"].as_str(),
            doc["error"]["retryable"].as_bool()
        ),
        (Some(2), Some("DISPATCH_RUN_UNAVAILABLE"), Some(true)),
        "{doc}"
    );
    assert_eq!(
        std::fs::read(&manifest).unwrap(),
        before,
        "a refused close leaves the manifest as it was"
    );
    holder.kill().unwrap();
    holder.wait().unwrap();

    let first = hermetic::canon()
        .args([
            "runs",
            "end",
            &run_id,
            "--run-outcome",
            "succeeded",
            "--json",
        ])
        .current_dir(dir.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let second = hermetic::canon()
        .args(["runs", "end", &run_id, "--run-outcome", "failed", "--json"])
        .current_dir(dir.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let outs = [
        first.wait_with_output().unwrap(),
        second.wait_with_output().unwrap(),
    ];
    let winners: Vec<usize> = outs
        .iter()
        .enumerate()
        .filter(|(_, o)| o.status.code() == Some(0))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        winners.len(),
        1,
        "exactly one close succeeds: {:?}",
        outs.iter().map(|o| o.status.code()).collect::<Vec<_>>()
    );
    let run: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    assert_eq!(run["status"], ["succeeded", "failed"][winners[0]], "{run}");
    assert!(run["ended_at"].is_string(), "{run}");
}
