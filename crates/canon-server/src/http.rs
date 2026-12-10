//! The server's HTTP front: the credential of a request (step 1 of ATIP-0038 Table T10, the deployment's own concern),
//! then the `atip` framing, the validation of the input document and the operation.

use std::io::Read as _;

use atip::http::{self, Access, Deployment, Framed, Head, Refusal, Response};
use atip::{Envelope, Meta};
use serde_json::{json, Map, Value};

use crate::catalog::{Served, TOOL};
use crate::errors::error;
use crate::oidc::{self, Rejected};
use crate::service::{Caller, Service};

/// The header an organization administrator's Forgejo token travels in.
pub const FORGEJO_TOKEN: &str = "Forgejo-Token";

/// One request as the server read it.
#[derive(Debug, Clone, Default)]
pub struct Incoming {
    pub method: String,
    /// The path and query string.
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Incoming {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(held, _)| held.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// The operations a request without a credential reaches; every other one needs one.
fn open(id: &str) -> bool {
    matches!(id, "server.get" | "schema")
}

/// The caller of `incoming`: `None` without a credential, else a verified CI identity or a Forgejo token, or the `401`/`503`
/// of a CI identity that does not verify.
fn caller(service: &Service, incoming: &Incoming, now: i64) -> Result<Option<Caller>, Refusal> {
    if let Some(bearer) = incoming
        .header("Authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
    {
        if !service.config.github_actions {
            return Err(Refusal::unauthenticated(
                "INVALID",
                "this server takes no CI identity token",
            ));
        }
        return match oidc::verify(bearer.trim(), &service.config.url, now) {
            Ok(claims) => Ok(Some(Caller::Ci(claims))),
            Err(Rejected::Expired) => Err(Refusal::unauthenticated(
                "EXPIRED",
                "the CI identity token has expired",
            )),
            Err(Rejected::Invalid(why)) => Err(Refusal::unauthenticated(
                "INVALID",
                format!("the CI identity token does not verify: {why}"),
            )),
            Err(Rejected::Unavailable(why)) => Err(Refusal::of_error(error(
                "UPSTREAM_UNAVAILABLE",
                format!("the CI identity issuer is unavailable: {why}"),
            ))),
        };
    }
    // A Forgejo token is asked of Forgejo by the operation that needs it (`Service::login_of`, `Service::repository`).
    Ok(incoming.header(FORGEJO_TOKEN).map(|token| Caller::Forgejo {
        token: token.trim().to_string(),
    }))
}

fn run(
    service: &Service,
    caller: Option<&Caller>,
    id: &str,
    arguments: &Map<String, Value>,
    now: i64,
) -> Result<Value, atip::Error> {
    let text = |name: &str| arguments.get(name).and_then(Value::as_str);
    match (id, caller) {
        ("server.get", _) => service.server(),
        ("repositories.get", Some(caller)) => {
            service.repository(caller, text("id").unwrap_or_default())
        }
        ("repositories.archive", Some(Caller::Forgejo { token })) => {
            service.archive(token, text("id").unwrap_or_default())
        }
        ("repositories.archive", _) => Err(error(
            "AUTHENTICATION_REQUIRED",
            "archiving takes an organization administrator's Forgejo-Token",
        )
        .reason("INVALID")),
        ("tokens.create", Some(caller)) => {
            let repository = text("repository").unwrap_or_default();
            let result = service.exchange(caller, repository, text("defaultBranch"), now);
            let (account, outcome) = match &result {
                Ok(token) => (
                    token["account"].as_str().unwrap_or_default().to_string(),
                    "ok".to_string(),
                ),
                Err(failure) => (String::new(), failure.code().to_string()),
            };
            eprintln!(
                "{}",
                json!({"event": "tokens.create", "caller": caller.shown(), "repository": repository, "account": account, "result": outcome})
            );
            result
        }
        _ => Err(error(
            "INTERNAL",
            format!("{id} reached the server without a caller"),
        )),
    }
}

/// The answer to `incoming` at the time `now` (unix seconds).
pub fn answer(service: &Service, served: &Served, incoming: &Incoming, now: i64) -> Response {
    let deployment = Deployment {
        base: &service.config.url,
        challenge: "Bearer realm=\"canon\"",
        invalid_challenge: "Bearer realm=\"canon\", error=\"invalid_token\"",
        max_age: 300,
        private: false,
    };
    let catalog = &served.catalog;
    let caller = match caller(service, incoming, now) {
        Ok(caller) => caller,
        Err(refusal) => return refusal.respond(catalog, &deployment),
    };
    let mut head = Head::new(&incoming.method, &incoming.target);
    head.content_type = incoming.header("Content-Type");
    head.content_length = incoming
        .header("Content-Length")
        .and_then(|value| value.trim().parse().ok());
    head.transfer_encoding = incoming.header("Transfer-Encoding").is_some();
    head.idempotency_key = incoming.header("Idempotency-Key");
    head.if_none_match = incoming.header("If-None-Match");
    let access = Access {
        caller: caller.is_some(),
        open: &open,
    };
    let call = match http::frame(catalog, "", &head, access) {
        Ok(Framed::Call(call)) => call,
        Ok(Framed::Options {
            allow,
            accept_query,
        }) => return http::options(catalog, &service.config.url, &allow, accept_query),
        Ok(Framed::Discovery(target)) => {
            return http::discovery(catalog, &deployment, &target, &head)
        }
        Err(refusal) => return refusal.respond(catalog, &deployment),
    };
    let document = match call.assemble(catalog, &incoming.body) {
        Ok(document) => document,
        Err(refusal) => return refusal.respond(catalog, &deployment),
    };
    let id = call.id().to_string();
    let request = match atip::input::document(&served.spec(&id), &document) {
        Ok(request) => request,
        Err(refusal) => {
            return Refusal::of_error(refusal)
                .on(&id, call.accept_query)
                .respond(catalog, &deployment)
        }
    };
    let meta = Meta::new(TOOL, &service.version, catalog.schema_version(&id)).operation(&id);
    let envelope: Envelope = match run(service, caller.as_ref(), &id, &request.arguments, now) {
        Ok(data) => Envelope::success(data, meta),
        Err(failure) => Envelope::failure(failure, meta),
    };
    http::respond(
        catalog,
        &deployment,
        &call,
        &head,
        &request.arguments,
        &envelope,
    )
}

/// Serve on `listen` (`host:port`) until the process ends.
///
/// # Errors
/// When the address cannot be bound.
pub fn serve(service: &Service, served: &Served, listen: &str) -> Result<(), String> {
    let server =
        tiny_http::Server::http(listen).map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    eprintln!(
        "{}",
        json!({"event": "serve", "listen": listen, "version": service.version})
    );
    for mut request in server.incoming_requests() {
        let mut incoming = Incoming {
            method: request.method().as_str().to_string(),
            target: request.url().to_string(),
            headers: request
                .headers()
                .iter()
                .map(|header| {
                    (
                        header.field.as_str().as_str().to_string(),
                        header.value.as_str().to_string(),
                    )
                })
                .collect(),
            body: Vec::new(),
        };
        // the framing refuses a body past `input.maxBytes`; one byte more shows it is past
        let limit = served
            .operations
            .iter()
            .map(|operation| operation.doc.input.max_bytes)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        if request
            .as_reader()
            .take(limit)
            .read_to_end(&mut incoming.body)
            .is_err()
        {
            continue;
        }
        let now = chrono::Utc::now().timestamp();
        let response = answer(service, served, &incoming, now);
        let mut reply =
            tiny_http::Response::from_string(response.body).with_status_code(response.status);
        for (name, value) in &response.headers {
            if let Ok(header) = tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()) {
                reply.add_header(header);
            }
        }
        // A client that went away is no reason to stop serving the next one.
        let _ = request.respond(reply);
    }
    Ok(())
}
