//! The steps of `meta.next` (ATIP-0001 1.4): `{operation, arguments, reason}`, and the command line a caller runs them with.

use serde_json::Value;

/// The words after `canon` that run `step`, as `atip::Step::to_argv` writes them (the control arguments as options, the rest as `--input`, a closing `--json`).
pub fn argv(step: &Value) -> Vec<String> {
    let arguments = step["arguments"].as_object().cloned().unwrap_or_default();
    atip::Step::new(
        step["operation"]
            .as_str()
            .unwrap_or_else(|| panic!("a step names its operation: {step}")),
        arguments,
    )
    .to_argv()
}
