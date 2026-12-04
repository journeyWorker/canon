//! The steps of `meta.next` (ATIP-0001 1.4): `{operation, arguments, reason}`, and the command line a caller runs them with.

use serde_json::Value;

/// The words after `canon` that run `step`, as `atip::Step::to_argv` writes them (the control arguments as options, the rest as `--input`, a closing `--json`).
pub fn argv(step: &Value) -> Vec<String> {
    let arguments = step["arguments"].as_object().cloned().unwrap_or_default();
    atip::Step::new(step["operation"].as_str().unwrap_or_else(|| panic!("a step names its operation: {step}")), arguments).to_argv()
}

/// The command line a person would type for `step`: `canon`, the words of its operation, its `id` as the operand, each other argument as `--name value`
/// (a list as one option for each value, a switch alone) and a closing `--json`. A word with a space or a quote is in single quotes.
pub fn line(step: &Value) -> String {
    fn word(text: &str) -> String {
        if !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || "_./:=@%+,#-".contains(c)) {
            text.to_string()
        } else {
            format!("'{}'", text.replace('\'', "'\\''"))
        }
    }
    fn text(value: &Value) -> String {
        value.as_str().map_or_else(|| value.to_string(), str::to_string)
    }
    let operation = step["operation"].as_str().unwrap_or_else(|| panic!("a step names its operation: {step}"));
    let mut words: Vec<String> = std::iter::once("canon".to_string()).chain(operation.split('.').map(str::to_string)).collect();
    let arguments = step["arguments"].as_object().cloned().unwrap_or_default();
    if let Some(id) = arguments.get("id") {
        words.push(word(&text(id)));
    }
    for (key, value) in arguments.iter().filter(|(key, _)| *key != "id") {
        let option: String = key.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect();
        match value {
            Value::Bool(true) => words.push(format!("--{option}")),
            Value::Array(values) => values.iter().for_each(|value| words.extend([format!("--{option}"), word(&text(value))])),
            value => words.extend([format!("--{option}"), word(&text(value))]),
        }
    }
    words.push("--json".to_string());
    words.join(" ")
}
