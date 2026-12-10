//! `prepare`: what the server needs on its Forgejo before it serves. It signs in once as Forgejo's admin user, makes the
//! admin token `canon-server` and writes it to `forgejo.adminTokenFile`, makes the CI and land accounts, and for every
//! owner the organization and its `writers` team. What is there already is left alone, except a `canon-server` token
//! whose value the file no longer holds (Forgejo shows a value once): that one is made again.

use serde_json::{json, Value};

use crate::config::Config;
use crate::forgejo::{Auth, Forgejo};

/// The scopes of the server's admin token; without `write:admin` the token exchange is refused (the spike).
pub const ADMIN_SCOPES: &[&str] = &[
    "write:admin",
    "write:organization",
    "write:repository",
    "write:user",
];

/// The team of an organization whose members write every records repository.
pub const WRITERS_TEAM: &str = "writers";

fn random_password() -> String {
    use ring::rand::SecureRandom as _;
    let mut bytes = [0_u8; 24];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .expect("the system random source is available");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn write_token(config: &Config, token: &str) -> Result<(), String> {
    use std::io::Write as _;
    let path = &config.admin_token_file;
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600)
    };
    let mut file = options
        .open(path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    file.write_all(format!("{token}\n").as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Run `prepare` as the admin user `user` with `password`: the report of what it made.
///
/// # Errors
/// A Forgejo call that failed, or the token file that cannot be written.
pub fn prepare(config: &Config, user: &str, password: &str) -> Result<Value, String> {
    let basic = Forgejo::new(
        &config.forgejo_url,
        Auth::Basic {
            user: user.to_string(),
            password: password.to_string(),
        },
    );
    let held = config.admin_token().ok();
    let working = match &held {
        Some(token) => basic
            .with_auth(Auth::Token(token.clone()))
            .me()
            .map_err(|e| e.to_string())?
            .is_some(),
        None => false,
    };
    let mut made = Vec::new();
    let token = if let (true, Some(token)) = (working, held) {
        token
    } else {
        let name = canon_model::remote::SERVER_TOKEN_NAME;
        if basic
            .own_token_names(user)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|held| held == name)
        {
            basic
                .delete_own_token(user, name)
                .map_err(|e| e.to_string())?;
        }
        let token = basic
            .create_own_token(user, name, ADMIN_SCOPES)
            .map_err(|e| e.to_string())?;
        write_token(config, &token.value)?;
        made.push(json!({"kind": "token", "name": name}));
        token.value
    };
    let admin = basic.with_auth(Auth::Token(token));
    for account in [&config.ci_account, &config.land_account] {
        if !admin.user_exists(account).map_err(|e| e.to_string())? {
            admin
                .create_user(account, &random_password())
                .map_err(|e| e.to_string())?;
            made.push(json!({"kind": "user", "name": account}));
        }
    }
    for owner in &config.owners {
        if !admin.org_exists(owner).map_err(|e| e.to_string())? {
            admin.create_org(user, owner).map_err(|e| e.to_string())?;
            made.push(json!({"kind": "organization", "name": owner}));
        }
        if !admin
            .teams(owner)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|team| team["name"].as_str() == Some(WRITERS_TEAM))
        {
            admin
                .ensure_writers_team(owner, WRITERS_TEAM)
                .map_err(|e| e.to_string())?;
            made.push(json!({"kind": "team", "name": format!("{owner}/{WRITERS_TEAM}")}));
        }
    }
    Ok(json!({"made": made}))
}
