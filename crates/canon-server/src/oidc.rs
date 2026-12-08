//! The CI identity: a GitHub Actions OIDC token (a JWT signed RS256), verified against the issuer's published keys.
//!
//! The issuer is GitHub's (`https://token.actions.githubusercontent.com`). A debug build reads
//! `CANON_SERVER_TEST_OIDC_ISSUER` instead, so a test drives the real server with its own issuer; a release build has no
//! such variable.

use std::time::Duration;

use base64::Engine as _;
use serde_json::Value;

/// GitHub Actions' issuer.
pub const GITHUB_ISSUER: &str = "https://token.actions.githubusercontent.com";

/// The issuer the server trusts.
pub fn issuer() -> String {
    #[cfg(debug_assertions)]
    {
        if let Some(test) = std::env::var("CANON_SERVER_TEST_OIDC_ISSUER")
            .ok()
            .filter(|value| !value.is_empty())
        {
            return test.trim_end_matches('/').to_string();
        }
    }
    GITHUB_ISSUER.to_string()
}

/// Why a token is not accepted.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// The signature, the issuer, the audience or the form is wrong: `INVALID`.
    Invalid(String),
    /// Past `exp`: `EXPIRED`.
    Expired,
    /// The issuer's keys could not be read: the token cannot be judged (`UPSTREAM_UNAVAILABLE`).
    Unavailable(String),
}

/// The claims the server reads from a verified token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claims {
    /// `<owner>/<name>` on GitHub.
    pub repository: String,
    pub repository_owner: String,
    /// `refs/heads/<branch>`, `refs/pull/<n>/merge`, ...
    pub git_ref: String,
    pub event_name: String,
}

fn decode(part: &str) -> Result<Vec<u8>, Rejected> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(part.trim_end_matches('='))
        .map_err(|e| Rejected::Invalid(format!("not base64url: {e}")))
}

/// One RSA signing key of the issuer.
struct RsaKey {
    kid: String,
    n: Vec<u8>,
    e: Vec<u8>,
}

/// The issuer's RSA signing keys.
fn keys(issuer: &str) -> Result<Vec<RsaKey>, Rejected> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .build()
        .into();
    let fetch = |url: &str| -> Result<Value, Rejected> {
        let mut response = agent
            .get(url)
            .call()
            .map_err(|e| Rejected::Unavailable(format!("{url}: {e}")))?;
        if response.status().as_u16() != 200 {
            return Err(Rejected::Unavailable(format!(
                "{url} answered {}",
                response.status()
            )));
        }
        response
            .body_mut()
            .read_json::<Value>()
            .map_err(|e| Rejected::Unavailable(format!("{url}: {e}")))
    };
    let discovery = fetch(&format!("{issuer}/.well-known/openid-configuration"))?;
    let jwks_uri = discovery["jwks_uri"]
        .as_str()
        .ok_or_else(|| Rejected::Unavailable("the issuer names no jwks_uri".to_string()))?
        .to_string();
    let jwks = fetch(&jwks_uri)?;
    let mut out = Vec::new();
    for key in jwks["keys"].as_array().into_iter().flatten() {
        if key["kty"].as_str() != Some("RSA") {
            continue;
        }
        let (Some(n), Some(e)) = (key["n"].as_str(), key["e"].as_str()) else {
            continue;
        };
        out.push(RsaKey {
            kid: key["kid"].as_str().unwrap_or_default().to_string(),
            n: decode(n)?,
            e: decode(e)?,
        });
    }
    Ok(out)
}

/// Verify `token` for the audience `audience` at the time `now` (unix seconds).
pub fn verify(token: &str, audience: &str, now: i64) -> Result<Claims, Rejected> {
    let issuer = issuer();
    let parts: Vec<&str> = token.split('.').collect();
    let [head, body, signature] = parts.as_slice() else {
        return Err(Rejected::Invalid("not a JWT of three parts".to_string()));
    };
    let header: Value = serde_json::from_slice(&decode(head)?)
        .map_err(|e| Rejected::Invalid(format!("the header is not JSON: {e}")))?;
    if header["alg"].as_str() != Some("RS256") {
        return Err(Rejected::Invalid(
            "the token is not signed RS256".to_string(),
        ));
    }
    let kid = header["kid"].as_str().unwrap_or_default();
    let signed = format!("{head}.{body}");
    let signature = decode(signature)?;
    let verified = keys(&issuer)?
        .into_iter()
        .filter(|key| kid.is_empty() || key.kid == kid)
        .any(|key| {
            ring::signature::RsaPublicKeyComponents {
                n: &key.n,
                e: &key.e,
            }
            .verify(
                &ring::signature::RSA_PKCS1_2048_8192_SHA256,
                signed.as_bytes(),
                &signature,
            )
            .is_ok()
        });
    if !verified {
        return Err(Rejected::Invalid(
            "the signature does not verify with the issuer's keys".to_string(),
        ));
    }
    let claims: Value = serde_json::from_slice(&decode(body)?)
        .map_err(|e| Rejected::Invalid(format!("the claims are not JSON: {e}")))?;
    if claims["iss"].as_str() != Some(issuer.as_str()) {
        return Err(Rejected::Invalid(format!("the issuer is not {issuer}")));
    }
    let audience_matches = match &claims["aud"] {
        Value::String(aud) => aud == audience,
        Value::Array(list) => list.iter().any(|aud| aud.as_str() == Some(audience)),
        _ => false,
    };
    if !audience_matches {
        return Err(Rejected::Invalid(format!("the audience is not {audience}")));
    }
    if claims["exp"].as_i64().is_none_or(|exp| exp <= now) {
        return Err(Rejected::Expired);
    }
    if claims["nbf"].as_i64().is_some_and(|nbf| nbf > now + 60) {
        return Err(Rejected::Invalid("the token is not valid yet".to_string()));
    }
    let text = |name: &str| {
        claims[name]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| Rejected::Invalid(format!("the token has no `{name}` claim")))
    };
    Ok(Claims {
        repository: text("repository")?,
        repository_owner: text("repository_owner")?,
        git_ref: text("ref")?,
        event_name: text("event_name")?,
    })
}
