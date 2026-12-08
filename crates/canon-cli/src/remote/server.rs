//! The canon server's operations as canon calls them (`atip/2` over HTTP, surface `v1`). A server error is said by its
//! own code (`AUTHENTICATION_REQUIRED`, `OWNER_DENIED`, `REPOSITORY_NOT_FOUND`, `REPOSITORY_CONFLICT`,
//! `UPSTREAM_UNAVAILABLE`): canon does not translate one into a `REMOTE_*` code, so one repository never names one
//! condition twice. No answer is `REMOTE_UNAVAILABLE`.

use std::time::Duration;

use canon_model::remote;
use serde_json::{json, Value};

use crate::cli_error::{refused, CliError};

/// The header an organization administrator's Forgejo token travels in.
pub const FORGEJO_TOKEN: &str = "Forgejo-Token";

/// The codes a server answer is said with.
const PASSED: &[&str] = &[
    "AUTHENTICATION_REQUIRED",
    "OWNER_DENIED",
    "REPOSITORY_CONFLICT",
    "REPOSITORY_NOT_FOUND",
    "UPSTREAM_UNAVAILABLE",
];

/// How a request proves who it is.
#[derive(Debug, Clone, Copy)]
pub enum Auth<'a> {
    None,
    /// A Forgejo token (`Forgejo-Token`).
    Forgejo(&'a str),
    /// A CI identity token (`Authorization: Bearer`).
    Bearer(&'a str),
}

/// A canon server.
#[derive(Debug, Clone)]
pub struct Server {
    base: String,
    agent: ureq::Agent,
}

/// What `server.get` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub version: String,
    pub layouts: Vec<u64>,
    pub surface: String,
    pub forgejo_version: String,
}

impl Server {
    /// The server at `url`; a call ends within `timeout`.
    pub fn new(url: &str, timeout: Duration) -> Server {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build()
            .into();
        Server {
            base: url.trim_end_matches('/').to_string(),
            agent,
        }
    }

    /// The server's URL.
    pub fn url(&self) -> &str {
        &self.base
    }

    fn unavailable(&self, why: &str) -> CliError {
        // The URL is not repeated, git's or the transport's words included: a URL can carry a credential.
        refused(
            "REMOTE_UNAVAILABLE",
            format!(
                "the canon server did not answer: {}",
                why.replace(&self.base, "<canon server>")
            ),
        )
    }

    fn call(
        &self,
        method: &str,
        path: &str,
        auth: Auth<'_>,
        body: Option<&Value>,
    ) -> Result<Value, CliError> {
        #[cfg(feature = "remote-fake")]
        if let Some(envelope) = super::fake::answer(method, path, auth, body) {
            return self.opened(&envelope);
        }
        let url = format!("{}/{}{path}", self.base, remote::SURFACE);
        let result = match (method, body, auth) {
            ("GET", _, Auth::None) => self.agent.get(&url).call(),
            ("GET", _, Auth::Forgejo(token)) => {
                self.agent.get(&url).header(FORGEJO_TOKEN, token).call()
            }
            ("GET", _, Auth::Bearer(token)) => self
                .agent
                .get(&url)
                .header("Authorization", &format!("Bearer {token}"))
                .call(),
            (_, body, auth) => {
                let request = self.agent.post(&url);
                let request = match auth {
                    Auth::None => request,
                    Auth::Forgejo(token) => request.header(FORGEJO_TOKEN, token),
                    Auth::Bearer(token) => {
                        request.header("Authorization", &format!("Bearer {token}"))
                    }
                };
                request.send_json(body.cloned().unwrap_or_else(|| json!({})))
            }
        };
        let mut response = result.map_err(|e| self.unavailable(&e.to_string()))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| self.unavailable(&e.to_string()))?;
        let envelope: Value = serde_json::from_str(&text).map_err(|e| {
            self.unavailable(&format!(
                "HTTP {status} with a body that is not an atip envelope: {e}"
            ))
        })?;
        self.opened(&envelope)
    }

    /// The data of the server's envelope, or its error said by its own code.
    fn opened(&self, envelope: &Value) -> Result<Value, CliError> {
        if envelope["ok"] == true {
            return Ok(envelope["data"].clone());
        }
        Err(self.passed(&envelope["error"]))
    }

    /// The server's error said by its own code.
    fn passed(&self, error: &Value) -> CliError {
        let code = error["code"].as_str().unwrap_or_default();
        let message = error["message"]
            .as_str()
            .unwrap_or("the canon server refused the request");
        let Some(code) = PASSED.iter().copied().find(|known| *known == code) else {
            return refused(
                "REMOTE_SERVER_UNSUPPORTED",
                format!("the canon server answered {code}: {message}"),
            )
            .received(code.to_string());
        };
        let mut built = refused(code, format!("the canon server: {message}"));
        let reason = error["reason"].as_str().and_then(|name| {
            crate::cli_error::code_info(code)
                .and_then(|row| row.reasons.iter().find(|reason| reason.reason == name))
        });
        if let Some(reason) = reason {
            built = built.reason(reason.reason);
        }
        if let Some(received) = error.get("received") {
            built = built.received(received.clone());
        }
        built
    }

    /// `server.get`, checked against what this canon reads.
    ///
    /// # Errors
    /// `REMOTE_UNAVAILABLE`, `UPSTREAM_UNAVAILABLE`, `REMOTE_SERVER_UNSUPPORTED` for another surface,
    /// `REMOTE_LAYOUT_UNSUPPORTED` for a server without layout 1.
    pub fn info(&self) -> Result<Info, CliError> {
        let data = self.call("GET", "/server", Auth::None, None)?;
        let info = Info {
            version: data["version"].as_str().unwrap_or_default().to_string(),
            layouts: data["layout"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .collect(),
            surface: data["surface"].as_str().unwrap_or_default().to_string(),
            forgejo_version: data["forgejoVersion"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        };
        if info.surface != remote::SURFACE {
            return Err(refused(
                "REMOTE_SERVER_UNSUPPORTED",
                format!(
                    "the canon server speaks surface {} and this canon {}",
                    info.surface,
                    remote::SURFACE
                ),
            )
            .received(info.surface.clone()));
        }
        if !info.layouts.contains(&u64::from(remote::LAYOUT)) {
            return Err(refused(
                "REMOTE_LAYOUT_UNSUPPORTED",
                format!(
                    "the canon server serves layouts {:?} and this canon reads layout {}",
                    info.layouts,
                    remote::LAYOUT
                ),
            ));
        }
        Ok(info)
    }

    /// `repositories.get` of `id`.
    ///
    /// # Errors
    /// The server's refusal, `REMOTE_UNAVAILABLE`.
    pub fn repository(&self, id: &str, token: &str) -> Result<Value, CliError> {
        self.call(
            "GET",
            &format!("/repositories/{id}"),
            Auth::Forgejo(token),
            None,
        )
    }

    /// `tokens.create` for `id` with `auth`; `default_branch` makes the repository on an administrator's request.
    ///
    /// # Errors
    /// The server's refusal, `REMOTE_UNAVAILABLE`.
    pub fn token(
        &self,
        id: &str,
        default_branch: Option<&str>,
        auth: Auth<'_>,
    ) -> Result<Value, CliError> {
        let mut body = json!({"repository": id});
        if let Some(branch) = default_branch {
            body["defaultBranch"] = json!(branch);
        }
        self.call("POST", "/tokens", auth, Some(&body))
    }

    /// `repositories.archive` of `id`.
    ///
    /// # Errors
    /// The server's refusal, `REMOTE_UNAVAILABLE`.
    pub fn archive(&self, id: &str, token: &str) -> Result<Value, CliError> {
        self.call(
            "POST",
            &format!("/repositories/{id}/archive"),
            Auth::Forgejo(token),
            None,
        )
    }
}
