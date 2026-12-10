#[path = "support/hermetic.rs"]
mod hermetic;

use serde_json::Value;

// 0.50 (#168): a removed command answers OPERATION_NOT_FOUND, and the operation its hint names is one of `error.expected`.
fn refusal(args: &[&str]) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let output = hermetic::canon()
        .args(args)
        .arg("--json")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{args:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn atip_release050_05_the_hinted_operation_is_one_of_expected() {
    for args in [
        &["brief", "show", "x"][..],
        &["brief", "check", "x"],
        &["change", "defer", "x"],
        &["change", "drop", "x"],
        &["subject", "status", "x"],
        &["divergence", "status"],
    ] {
        let reply = refusal(args);
        assert_eq!(
            reply["error"]["code"], "OPERATION_NOT_FOUND",
            "{args:?}: {reply}"
        );
        let operation = reply["error"]["hint"]["operation"]
            .as_str()
            .unwrap_or_else(|| panic!("{args:?}: no hint.operation: {reply}"));
        let expected = reply["error"]["expected"].as_array().unwrap();
        assert!(
            expected.iter().any(|value| value == operation),
            "{args:?}: {operation} not in {expected:?}"
        );
    }
}

#[test]
fn atip_release050_06_a_removed_command_whose_hint_has_no_operation_adds_nothing() {
    let reply = refusal(&["nosuch-command"]);
    assert_eq!(reply["error"]["code"], "OPERATION_NOT_FOUND", "{reply}");
    assert!(reply["error"]["hint"]["operation"].is_null(), "{reply}");
}
