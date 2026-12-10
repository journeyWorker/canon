//! D6 (0.28): the old spellings of the destructive leaves and of the leaves
//! renamed with them are usage errors that name the new form.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::process::Output;

fn canon(args: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    hermetic::canon()
        .args(args)
        .arg("--json")
        .current_dir(dir.path())
        .output()
        .expect("spawn canon")
}

fn usage_hint(args: &[&str], code: &str) -> serde_json::Value {
    let out = canon(args);
    assert_eq!(
        out.status.code(),
        Some(2),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let body: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(body["error"]["code"], code, "{args:?}: {body}");
    body["error"]["hint"].clone()
}

#[test]
fn renamed_leaves_and_options_exit_2_and_name_the_new_spelling() {
    assert_eq!(
        usage_hint(&["evidence", "vault"], "OPERATION_NOT_FOUND")["operation"],
        "artifacts.store"
    );
    assert_eq!(
        usage_hint(&["ingest", "artifacts"], "OPERATION_NOT_FOUND")["operation"],
        "ingest-records"
    );
    let hint = usage_hint(
        &[
            "ingest-plans",
            "--dialect",
            "superpowers",
            "--source",
            "plans",
        ],
        "INPUT_INVALID",
    );
    assert_eq!(hint["arguments"]["planSource"], "plans", "{hint}");
}

#[test]
fn commit_and_plan_digest_come_together_and_purge_takes_only_its_four_kinds() {
    for args in [
        &["ledger", "compact", "--commit"][..],
        &["migrate", "--commit"],
    ] {
        assert_eq!(canon(args).status.code(), Some(2), "{args:?}");
    }
    assert_eq!(
        canon(&["purge", "--kind", "evidence", "--before", "2026-01-01"])
            .status
            .code(),
        Some(2),
        "evidence is not a purge kind"
    );
}
