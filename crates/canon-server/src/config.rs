//! The canon server's settings file (YAML), one file for the chart and the compose setup:
//!
//! ```yaml
//! url: https://canon.example.com          # the server's outside address; the audience of CI identity tokens
//! forgejo:
//!   url: http://forgejo:3000              # where the server reaches Forgejo
//!   adminTokenFile: /var/lib/canon/admin-token
//!   ciAccount: canon-ci
//!   landAccount: canon-land
//! owners: [acme]                          # the owners served, each a Forgejo organization of the same name
//! ci: [{kind: github-actions}]
//! tokenTtl: 1h
//! enableTokenTtl: 10m
//! ```
//!
//! Sign-in sources and quotas are Forgejo's own settings, not this file's.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

/// Why the settings file cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("{path} is not a valid settings file: {source}")]
    Parse {
        path: String,
        source: serde_yaml::Error,
    },
    #[error("{path}: `{field}` {problem}")]
    Invalid {
        path: String,
        field: &'static str,
        problem: String,
    },
}

/// A CI identity the server takes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CiKind {
    GithubActions,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ForgejoFile {
    url: String,
    admin_token_file: PathBuf,
    ci_account: String,
    land_account: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct File {
    url: String,
    forgejo: ForgejoFile,
    owners: Vec<String>,
    #[serde(default)]
    ci: Vec<CiKind>,
    #[serde(default)]
    token_ttl: Option<String>,
    #[serde(default)]
    enable_token_ttl: Option<String>,
}

/// The server's settings, resolved.
#[derive(Debug, Clone)]
pub struct Config {
    /// The outside address, without a trailing `/`.
    pub url: String,
    /// Where the server reaches Forgejo, without a trailing `/`.
    pub forgejo_url: String,
    pub admin_token_file: PathBuf,
    pub ci_account: String,
    pub land_account: String,
    /// Lowercase owners, each a Forgejo organization.
    pub owners: Vec<String>,
    pub github_actions: bool,
    pub token_ttl: Duration,
    pub enable_token_ttl: Duration,
}

/// `30s`, `10m`, `1h`, `2d`: a positive whole number and a unit.
pub fn parse_duration(text: &str) -> Option<Duration> {
    let text = text.trim();
    let unit = text.chars().last()?;
    let number: u64 = text[..text.len() - unit.len_utf8()]
        .parse()
        .ok()
        .filter(|n| *n > 0)?;
    let seconds = match unit {
        's' => number,
        'm' => number.checked_mul(60)?,
        'h' => number.checked_mul(3600)?,
        'd' => number.checked_mul(86_400)?,
        _ => return None,
    };
    Some(Duration::from_secs(seconds))
}

fn is_http_url(text: &str) -> bool {
    text.strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
}

impl Config {
    /// Read the settings file at `path`.
    pub fn load(path: &Path) -> Result<Config, ConfigError> {
        let shown = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: shown.clone(),
            source,
        })?;
        Config::parse(&text, &shown)
    }

    /// Read a settings text; `path` names it in an error.
    pub fn parse(text: &str, path: &str) -> Result<Config, ConfigError> {
        let file: File = serde_yaml::from_str(text).map_err(|source| ConfigError::Parse {
            path: path.to_string(),
            source,
        })?;
        let invalid = |field: &'static str, problem: &str| ConfigError::Invalid {
            path: path.to_string(),
            field,
            problem: problem.to_string(),
        };
        if !is_http_url(&file.url) {
            return Err(invalid("url", "is not an http(s) URL"));
        }
        if !is_http_url(&file.forgejo.url) {
            return Err(invalid("forgejo.url", "is not an http(s) URL"));
        }
        let account = |name: &str| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        if !account(&file.forgejo.ci_account) {
            return Err(invalid("forgejo.ciAccount", "is not a Forgejo user name"));
        }
        if !account(&file.forgejo.land_account)
            || file.forgejo.land_account == file.forgejo.ci_account
        {
            return Err(invalid(
                "forgejo.landAccount",
                "is not a Forgejo user name other than forgejo.ciAccount",
            ));
        }
        if file.owners.is_empty() || !file.owners.iter().all(|owner| account(owner)) {
            return Err(invalid(
                "owners",
                "is not a list of one or more Forgejo organization names",
            ));
        }
        let ttl = |field: &'static str, given: Option<String>, default: Duration| match given {
            None => Ok(default),
            Some(text) => parse_duration(&text)
                .ok_or_else(|| invalid(field, "is not a duration such as 10m or 1h")),
        };
        Ok(Config {
            url: file.url.trim_end_matches('/').to_string(),
            forgejo_url: file.forgejo.url.trim_end_matches('/').to_string(),
            admin_token_file: file.forgejo.admin_token_file,
            ci_account: file.forgejo.ci_account,
            land_account: file.forgejo.land_account,
            owners: file
                .owners
                .iter()
                .map(|owner| owner.to_ascii_lowercase())
                .collect(),
            github_actions: file.ci.contains(&CiKind::GithubActions),
            token_ttl: ttl("tokenTtl", file.token_ttl, Duration::from_secs(3600))?,
            enable_token_ttl: ttl(
                "enableTokenTtl",
                file.enable_token_ttl,
                Duration::from_secs(600),
            )?,
        })
    }

    /// The admin token `prepare` wrote, trimmed.
    pub fn admin_token(&self) -> Result<String, String> {
        let text = std::fs::read_to_string(&self.admin_token_file).map_err(|e| {
            format!(
                "cannot read the admin token file {}: {e}",
                self.admin_token_file.display()
            )
        })?;
        let token = text.trim().to_string();
        if token.is_empty() {
            return Err(format!(
                "the admin token file {} is empty; run `canon-server prepare`",
                self.admin_token_file.display()
            ));
        }
        Ok(token)
    }

    /// Whether the server serves `owner`.
    pub fn serves(&self, owner: &str) -> bool {
        self.owners
            .iter()
            .any(|served| served.eq_ignore_ascii_case(owner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "url: https://canon.example.com/\nforgejo:\n  url: http://forgejo:3000\n  adminTokenFile: /t\n  ciAccount: canon-ci\n  landAccount: canon-land\nowners: [Acme]\nci: [{kind: github-actions}]\n";

    #[test]
    fn the_defaults_are_an_hour_and_ten_minutes_and_owners_are_lowercase() {
        let config = Config::parse(GOOD, "c.yaml").unwrap();
        assert_eq!(
            (config.token_ttl, config.enable_token_ttl),
            (Duration::from_secs(3600), Duration::from_secs(600))
        );
        assert_eq!(config.url, "https://canon.example.com");
        assert!(config.serves("acme") && config.github_actions);
    }

    #[test]
    fn a_bad_value_names_its_key() {
        for (text, field) in [
            (
                GOOD.replace("tokenTtl", "x")
                    .replace("ci: [", "tokenTtl: soon\nci: ["),
                "tokenTtl",
            ),
            (
                GOOD.replace("landAccount: canon-land", "landAccount: canon-ci"),
                "forgejo.landAccount",
            ),
            (GOOD.replace("owners: [Acme]", "owners: []"), "owners"),
            (
                GOOD.replace("url: https://canon.example.com/", "url: canon"),
                "url",
            ),
        ] {
            match Config::parse(&text, "c.yaml") {
                Err(ConfigError::Invalid { field: found, .. }) => {
                    assert_eq!(found, field, "{text}");
                }
                other => panic!("{text}: {other:?}"),
            }
        }
        assert!(matches!(
            Config::parse(&format!("{GOOD}quota: 3\n"), "c.yaml"),
            Err(ConfigError::Parse { .. })
        ));
    }
}
