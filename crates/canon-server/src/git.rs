//! The git runs of `check` and `backup`. A token reaches git only through the child's environment
//! (`GIT_CONFIG_*`), never on its command line or in a URL.

use std::path::Path;
use std::process::{Command, Output};

use base64::Engine as _;

/// `git` in `dir` with `args`, authenticated with `token` (Forgejo takes a token as the user of HTTP basic with the
/// password `x-oauth-basic`).
pub fn run(dir: &Path, token: Option<&str>, args: &[&str]) -> std::io::Result<Output> {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    let mut config: Vec<(&str, String)> = vec![
        ("credential.helper", String::new()),
        ("user.name", "canon-server".into()),
        ("user.email", "canon-server@canon.invalid".into()),
    ];
    if let Some(token) = token {
        let basic =
            base64::engine::general_purpose::STANDARD.encode(format!("{token}:x-oauth-basic"));
        config.push(("http.extraHeader", format!("Authorization: Basic {basic}")));
    }
    command.env("GIT_CONFIG_COUNT", config.len().to_string());
    for (at, (key, value)) in config.iter().enumerate() {
        command
            .env(format!("GIT_CONFIG_KEY_{at}"), key)
            .env(format!("GIT_CONFIG_VALUE_{at}"), value);
    }
    command.output()
}

/// [`run`], `Ok` with stdout when git exits 0, else its stderr.
pub fn ok(dir: &Path, token: Option<&str>, args: &[&str]) -> Result<String, String> {
    let output = run(dir, token, args).map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
