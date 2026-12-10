//! The server's error registry: the universal core codes and the five codes of its operations. The CLI says the five by
//! their names (it does not translate them into `REMOTE_*`), so one repository is never two spellings of one condition.

use atip::{CodeInfo, Condition, ReasonInfo};

const AUTHENTICATION_REASONS: &[ReasonInfo] = &[
    ReasonInfo { reason: "EXPIRED", meaning: "the CI identity token is past its `exp`", fix: "Request a new identity token and exchange it again." },
    ReasonInfo { reason: "INVALID", meaning: "the CI identity token's signature, issuer or audience does not verify, or Forgejo refused the `Forgejo-Token`", fix: "Request a new identity token for this server's URL, or create a new Forgejo token, and try again." },
    ReasonInfo { reason: "MISSING", meaning: "the request carries neither `Authorization: Bearer` nor `Forgejo-Token`", fix: "Send a CI identity token as `Authorization: Bearer`, or a Forgejo token as `Forgejo-Token`." },
];

const OWNER_REASONS: &[ReasonInfo] = &[
    ReasonInfo { reason: "NOT_ALLOWED", meaning: "the owner is not among the owners this server serves, or the identity token names another repository than the one asked for", fix: "Ask the operator to add the owner, or ask for the repository the token names." },
    ReasonInfo { reason: "NOT_ORG_OWNER", meaning: "the Forgejo user is not in the organization's `Owners` team", fix: "Ask an organization administrator, or have one add you to `Owners`." },
];

/// Every code the server answers, sorted by code.
pub const CODES: &[CodeInfo] = &[
    CodeInfo::core("AUTHENTICATION_REQUIRED", "the request's credential is missing or does not verify (HTTP 401); nothing was made", "Send a valid credential as the reason says.", AUTHENTICATION_REASONS),
    CodeInfo::core("INPUT_INVALID", "the request's input breaks the operation's arguments", "Correct the input the error's `field` names.", &[]),
    CodeInfo::core("INPUT_TOO_LARGE", "the request body is larger than the operation takes", "Send a smaller body.", &[]),
    CodeInfo::core("INTERNAL", "the server failed in a way it did not expect", "Report the error to the server's operator.", &[]),
    CodeInfo::core("OPERATION_NOT_FOUND", "the path names no operation of this server", "Use a route of the server's OpenAPI document.", &[]),
    CodeInfo::core("OPERATION_REQUIRED", "the path names no operation", "Name an operation of the server's OpenAPI document.", &[]),
    CodeInfo::of("OWNER_DENIED", Condition::Denied, "the credential verified but is not allowed for that owner (HTTP 403); nothing was made", "Follow the reason's fix.", OWNER_REASONS),
    CodeInfo::of("REPOSITORY_CONFLICT", Condition::Conflict, "the records repository already holds records other than its first commit, so `remote enable` does not write over it; nothing was made", "Pick the right repository, or have an organization administrator delete it in Forgejo, then try again.", &[]),
    CodeInfo::of("REPOSITORY_NOT_FOUND", Condition::NotFound, "the server has no records repository of that id; nothing was made", "Run `canon remote enable` first, or name the right repository.", &[]),
    CodeInfo::of("UPSTREAM_UNAVAILABLE", Condition::Unavailable, "the server could not reach its Forgejo or the CI identity issuer; nothing was made", "Wait for the service to come back, then try again.", &[]),
];

/// The row of `code`.
///
/// # Panics
/// When `code` is not in [`CODES`]: a bug of the server.
pub fn row(code: &str) -> &'static CodeInfo {
    CODES
        .iter()
        .find(|row| row.code == code)
        .unwrap_or_else(|| panic!("{code} is not in the server's registry"))
}

/// An error of `code` with `message`.
pub fn error(code: &str, message: impl Into<String>) -> atip::Error {
    atip::Error::new(row(code), message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_holds_the_universal_codes_and_is_sorted() {
        for code in atip::condition::UNIVERSAL_CODES {
            assert!(CODES.iter().any(|row| row.code == code), "{code}");
        }
        let names: Vec<&str> = CODES.iter().map(|row| row.code).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
    }
}
