//! The credentials canon keeps for canon servers: `canon/remote-credentials.json` in the user's configuration directory
//! (`XDG_CONFIG_HOME`, else `~/.config`), mode 0600, one entry per server URL. canon reads a token from nowhere else;
//! `--from-ci` reads GitHub Actions' variables to get one. A token reaches git only through the child's environment.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::cli_error::{refused, CliError};

/// The file under the configuration directory.
pub const FILE: &str = "canon/remote-credentials.json";

/// What canon keeps for one server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// `token`: a Forgejo token `remote login` stored; `ci`: a token `remote exchange` got.
    pub kind: String,
    pub token: String,
    /// The Forgejo account the token belongs to (`ci` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The records repository it is narrowed to (`ci` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// When it stops working, RFC 3339 (`ci` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

impl Entry {
    /// Whether the entry is past its expiry at `now`.
    pub fn expired(&self, now: chrono::DateTime<chrono::Utc>) -> bool {
        self.expires_at.as_deref().and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok()).is_some_and(|at| at <= now)
    }

    /// The configuration git reads from its environment to send this token: HTTP basic with the token as the user and
    /// the password `x-oauth-basic`, which Forgejo takes as the token.
    pub fn git_config(&self) -> Vec<(String, String)> {
        use base64::Engine as _;
        let basic = base64::engine::general_purpose::STANDARD.encode(format!("{}:x-oauth-basic", self.token));
        vec![("credential.helper".into(), String::new()), ("http.extraHeader".into(), format!("Authorization: Basic {basic}"))]
    }
}

/// The state of the credential for one server, as `remote.get` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    None,
    Valid(Entry),
    Expired(Entry),
}

impl State {
    pub fn name(&self) -> &'static str {
        match self {
            State::None => "none",
            State::Valid(_) => "valid",
            State::Expired(_) => "expired",
        }
    }
}

/// The credentials file, `None` when neither `XDG_CONFIG_HOME` nor `HOME` names a directory.
pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()).map(PathBuf::from).or_else(|| std::env::var_os("HOME").filter(|value| !value.is_empty()).map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join(FILE))
}

/// A server URL as the file keys it: without a trailing `/`.
pub fn key(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

fn load() -> BTreeMap<String, Entry> {
    path().and_then(|file| std::fs::read_to_string(file).ok()).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

fn store(entries: &BTreeMap<String, Entry>) -> std::io::Result<()> {
    let file = path().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "neither XDG_CONFIG_HOME nor HOME is set"))?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(entries).map_err(std::io::Error::other)? + "\n";
    let temp = file.with_extension("json.tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600)
    };
    {
        use std::io::Write as _;
        let mut out = options.open(&temp)?;
        out.write_all(text.as_bytes())?;
        out.sync_all()?;
    };
    std::fs::rename(&temp, &file)
}

/// The entry kept for `url`.
pub fn get(url: &str) -> Option<Entry> {
    load().remove(&key(url))
}

/// Keep `entry` for `url`, replacing what was kept.
///
/// # Errors
/// When the file cannot be written.
pub fn put(url: &str, entry: Entry) -> std::io::Result<()> {
    let mut entries = load();
    entries.insert(key(url), entry);
    store(&entries)
}

/// Forget `url`: whether there was an entry.
///
/// # Errors
/// When the file cannot be written.
pub fn remove(url: &str) -> std::io::Result<bool> {
    let mut entries = load();
    let removed = entries.remove(&key(url)).is_some();
    if removed {
        store(&entries)?;
    }
    Ok(removed)
}

/// The state of the credential for `url` at `now`.
pub fn state(url: &str, now: chrono::DateTime<chrono::Utc>) -> State {
    match get(url) {
        None => State::None,
        Some(entry) if entry.expired(now) => State::Expired(entry),
        Some(entry) => State::Valid(entry),
    }
}

/// The credential for `url`, before anything is sent.
///
/// # Errors
/// `REMOTE_CREDENTIAL_REQUIRED` without one, `REMOTE_CREDENTIAL_EXPIRED` past its expiry.
pub fn require(url: &str) -> Result<Entry, CliError> {
    match state(url, chrono::Utc::now()) {
        State::Valid(entry) => Ok(entry),
        State::None => Err(refused("REMOTE_CREDENTIAL_REQUIRED", format!("canon keeps no credential for {}", key(url))).received(key(url))),
        State::Expired(entry) => Err(refused("REMOTE_CREDENTIAL_EXPIRED", format!("the credential for {} expired at {}", key(url), entry.expires_at.unwrap_or_default())).received(key(url))),
    }
}

/// The write failure of the credentials file as an error.
pub fn write_error(error: &std::io::Error) -> CliError {
    let shown = path().map_or_else(|| FILE.to_string(), |file| file.display().to_string());
    crate::cli_error::refused("WRITE_DENIED", format!("cannot write {shown}: {error}"))
}
