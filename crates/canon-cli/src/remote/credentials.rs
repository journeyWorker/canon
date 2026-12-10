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
        self.expires_at
            .as_deref()
            .and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok())
            .is_some_and(|at| at <= now)
    }

    /// The configuration git reads from its environment to send this token to `url` and nowhere else: HTTP basic with the
    /// token as the user and the password `x-oauth-basic`, which Forgejo takes as the token.
    pub fn git_config(&self, url: &str) -> Vec<(String, String)> {
        use base64::Engine as _;
        let basic = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:x-oauth-basic", self.token));
        vec![
            ("credential.helper".into(), String::new()),
            (
                format!("http.{url}.extraHeader"),
                format!("Authorization: Basic {basic}"),
            ),
        ]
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
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        })?;
    Some(base.join(FILE))
}

/// A server URL as the file keys it: without a trailing `/`.
pub fn key(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

/// A `--url` naming a canon server, as the file keys it: an `http://` or `https://` URL with a host, as canon.yaml's
/// `remote.url` must be.
///
/// # Errors
/// `INPUT_INVALID` (`INVALID_VALUE`, field `/url`) for anything else.
pub fn server_url(url: &str) -> Result<String, CliError> {
    let key = key(url);
    let host = key
        .strip_prefix("https://")
        .or_else(|| key.strip_prefix("http://"))
        .unwrap_or_default();
    if host.is_empty() || host.starts_with('/') {
        return Err(refused(
            "INPUT_INVALID",
            "the value is not the URL of a canon server: give it as https://<host>",
        )
        .reason("INVALID_VALUE")
        .field("/url"));
    }
    Ok(key)
}

/// The kept entries: none when there is no file; an error for a file that cannot be read or is not the file canon writes,
/// so that a write never drops the other servers' entries.
fn load() -> std::io::Result<BTreeMap<String, Entry>> {
    let Some(file) = path() else {
        return Ok(BTreeMap::new());
    };
    match std::fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is not a credentials file canon wrote: {e}",
                    file.display()
                ),
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error),
    }
}

fn store(entries: &BTreeMap<String, Entry>) -> std::io::Result<()> {
    let file = path().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "neither XDG_CONFIG_HOME nor HOME is set",
        )
    })?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(entries).map_err(std::io::Error::other)? + "\n";
    // a file of this process alone, made new so that it has mode 0600 whatever a leftover had
    let temp = file.with_extension(format!("json.{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&temp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600)
    };
    let written = (|| {
        use std::io::Write as _;
        let mut out = options.open(&temp)?;
        out.write_all(text.as_bytes())?;
        out.sync_all()?;
        std::fs::rename(&temp, &file)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

/// The entry kept for `url`.
pub fn get(url: &str) -> Option<Entry> {
    load().ok()?.remove(&key(url))
}

/// Keep `entry` for `url`, replacing what was kept.
///
/// # Errors
/// When the file cannot be written.
pub fn put(url: &str, entry: Entry) -> std::io::Result<()> {
    let mut entries = load()?;
    entries.insert(key(url), entry);
    store(&entries)
}

/// Forget `url`: whether there was an entry.
///
/// # Errors
/// When the file cannot be written.
pub fn remove(url: &str) -> std::io::Result<bool> {
    let mut entries = load()?;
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
        State::None => Err(refused(
            "REMOTE_CREDENTIAL_REQUIRED",
            "canon keeps no credential for this canon server",
        )),
        State::Expired(entry) => Err(refused(
            "REMOTE_CREDENTIAL_EXPIRED",
            format!(
                "the credential for this canon server expired at {}",
                entry.expires_at.unwrap_or_default()
            ),
        )),
    }
}

/// The write failure of the credentials file as an error.
pub fn write_error(error: &std::io::Error) -> CliError {
    let shown = path().map_or_else(|| FILE.to_string(), |file| file.display().to_string());
    crate::cli_error::refused("WRITE_DENIED", format!("cannot write {shown}: {error}"))
}
