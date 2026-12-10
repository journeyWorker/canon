//! A hermetic remote-mode setup for the tests of `canon-server` and of `canon remote`: Forgejo 17 with `REQUIRE_SIGNIN_VIEW = true` as canon's chart sets it (the `forgejo` binary on
//! `PATH`, or `CANON_TEST_FORGEJO`) on a free loopback port with SQLite under a temporary directory, the canon server prepared
//! and serving, and a stand-in for GitHub on another loopback port: the OIDC issuer of Actions identity tokens (a test RSA
//! key, `fixtures/oidc-test-key.pk8`), the Actions token request endpoint and the pull-request lookup of `remote land`. No
//! test reaches a host outside the machine.

#![expect(
    dead_code,
    reason = "each test binary that includes this file uses a part of it"
)]

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::{json, Value};
use tempfile::TempDir;

/// The organization the server serves, and the one it does not.
pub const OWNER: &str = "acme";
pub const OTHER_OWNER: &str = "other";
/// The Forgejo users: the instance admin, an owner of `acme`, and a member of no Owners team.
pub const ADMIN: &str = "forgejo-admin";
pub const ALICE: &str = "alice";
pub const BOB: &str = "bob";
pub const CI_ACCOUNT: &str = "canon-ci";
pub const LAND_ACCOUNT: &str = "canon-land";

const JWKS: &str = include_str!("../fixtures/oidc-test-jwks.json");
const SIGNING_KEY: &[u8] = include_bytes!("../fixtures/oidc-test-key.pk8");

/// A free loopback port.
pub fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .expect("a free loopback port")
}

/// Wait until `ready`; past `limit` fail with what `log` names.
fn wait_until(what: &str, limit: Duration, log: &Path, mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < limit,
            "{what} was not ready within {limit:?}; its log:\n{}",
            std::fs::read_to_string(log).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// `(status, body as JSON or Null)` of an HTTP request.
pub fn http(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
) -> (u16, Value) {
    let agent = agent();
    let result = match method {
        "GET" => headers
            .iter()
            .fold(agent.get(url), |request, (name, value)| {
                request.header(*name, *value)
            })
            .call(),
        "DELETE" => headers
            .iter()
            .fold(agent.delete(url), |request, (name, value)| {
                request.header(*name, *value)
            })
            .call(),
        _ => {
            let request = match method {
                "PATCH" => agent.patch(url),
                "PUT" => agent.put(url),
                _ => agent.post(url),
            };
            headers
                .iter()
                .fold(request, |request, (name, value)| {
                    request.header(*name, *value)
                })
                .send_json(body.cloned().unwrap_or_else(|| json!({})))
        }
    };
    match result {
        Ok(mut response) => {
            let status = response.status().as_u16();
            let text = response.body_mut().read_to_string().unwrap_or_default();
            (status, serde_json::from_str(&text).unwrap_or(Value::Null))
        }
        Err(error) => panic!("{method} {url}: {error}"),
    }
}

fn basic(user: &str, password: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
    )
}

// ── the stand-in for GitHub ──

/// The claims the next Actions identity token carries.
#[derive(Debug, Clone)]
pub struct Job {
    /// `<owner>/<name>` on GitHub.
    pub repository: String,
    /// `refs/heads/<branch>` or `refs/pull/<n>/merge`.
    pub git_ref: String,
    pub event_name: String,
    /// Seconds from now to the token's `exp` (negative: already expired).
    pub expires_in: i64,
    /// The audience; `None` is the one the job asks for.
    pub audience: Option<String>,
}

#[derive(Debug, Default)]
struct GithubState {
    job: Option<Job>,
    /// Product commit → the head branch of its pull request.
    pulls: BTreeMap<String, String>,
}

/// The OIDC issuer of GitHub Actions, its token request endpoint and the pull-request lookup.
pub struct Github {
    pub url: String,
    state: Arc<Mutex<GithubState>>,
    server: Arc<tiny_http::Server>,
}

impl Drop for Github {
    fn drop(&mut self) {
        self.server.unblock();
    }
}

fn sign(claims: &Value) -> String {
    let encode = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let head = encode(
        json!({"alg": "RS256", "typ": "JWT", "kid": "canon-test"})
            .to_string()
            .as_bytes(),
    );
    let body = encode(claims.to_string().as_bytes());
    let signed = format!("{head}.{body}");
    let key =
        ring::signature::RsaKeyPair::from_pkcs8(SIGNING_KEY).expect("the test key is PKCS#8 RSA");
    let mut signature = vec![0_u8; key.public().modulus_len()];
    key.sign(
        &ring::signature::RSA_PKCS1_SHA256,
        &ring::rand::SystemRandom::new(),
        signed.as_bytes(),
        &mut signature,
    )
    .expect("sign");
    format!("{signed}.{}", encode(&signature))
}

impl Github {
    fn start() -> Github {
        let port = free_port();
        let url = format!("http://127.0.0.1:{port}");
        let server = Arc::new(
            tiny_http::Server::http(("127.0.0.1", port)).expect("bind the GitHub stand-in"),
        );
        let state = Arc::new(Mutex::new(GithubState::default()));
        let (issuer, held, serving) = (url.clone(), Arc::clone(&state), Arc::clone(&server));
        std::thread::spawn(move || {
            for mut request in serving.incoming_requests() {
                let target = request.url().to_string();
                let mut body = String::new();
                let _ = request.as_reader().read_to_string(&mut body);
                let (status, answer) = Github::answer(&issuer, &held, &target);
                let _ = request.respond(
                    tiny_http::Response::from_string(answer.to_string()).with_status_code(status),
                );
            }
        });
        Github { url, state, server }
    }

    fn answer(issuer: &str, state: &Mutex<GithubState>, target: &str) -> (u16, Value) {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        match path {
            "/.well-known/openid-configuration" => (
                200,
                json!({"issuer": issuer, "jwks_uri": format!("{issuer}/jwks")}),
            ),
            "/jwks" => (
                200,
                serde_json::from_str(JWKS).expect("the JWKS fixture is JSON"),
            ),
            "/token" => {
                let Some(job) = state.lock().expect("state").job.clone() else {
                    return (404, json!({"message": "no job"}));
                };
                let asked = query
                    .split('&')
                    .find_map(|pair| pair.strip_prefix("audience="))
                    .map_or_default(|aud| aud.replace("%3A", ":").replace("%2F", "/"));
                let now = chrono::Utc::now().timestamp();
                let owner = job
                    .repository
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                let claims = json!({
                    "iss": issuer, "aud": job.audience.clone().unwrap_or(asked), "exp": now + job.expires_in, "iat": now - 5, "nbf": now - 5,
                    "repository": job.repository, "repository_owner": owner, "ref": job.git_ref, "event_name": job.event_name,
                });
                (200, json!({"value": sign(&claims)}))
            }
            _ => {
                // /repos/<owner>/<name>/commits/<sha>/pulls
                let parts: Vec<&str> = path.split('/').collect();
                if let ["", "repos", _, _, "commits", sha, "pulls"] = parts.as_slice() {
                    let pulls = state
                        .lock()
                        .expect("state")
                        .pulls
                        .get(*sha)
                        .map_or_else(|| json!([]), |head| json!([{"head": {"ref": head}}]));
                    return (200, pulls);
                }
                (404, json!({"message": "not found"}))
            }
        }
    }

    /// The claims of the next identity token.
    pub fn set_job(&self, job: Job) {
        self.state.lock().expect("state").job = Some(job);
    }

    /// A signed identity token for `job`, for a request made by hand.
    pub fn identity(&self, job: &Job, audience: &str) -> String {
        let now = chrono::Utc::now().timestamp();
        let owner = job.repository.split('/').next().unwrap_or_default();
        sign(&json!({
            "iss": self.url, "aud": job.audience.clone().unwrap_or_else(|| audience.to_string()), "exp": now + job.expires_in, "iat": now - 5,
            "repository": job.repository, "repository_owner": owner, "ref": job.git_ref, "event_name": job.event_name,
        }))
    }

    /// Say that the product commit `sha` was merged from the pull request of `head`.
    pub fn set_pull(&self, sha: &str, head: &str) {
        self.state
            .lock()
            .expect("state")
            .pulls
            .insert(sha.to_string(), head.to_string());
    }

    /// The environment of a GitHub Actions job for `canon … --from-ci`.
    pub fn job_env(
        &self,
        repository: &str,
        head_ref: Option<&str>,
        ref_name: &str,
    ) -> Vec<(String, String)> {
        let mut env = vec![
            ("GITHUB_ACTIONS".to_string(), "true".to_string()),
            ("CI".to_string(), "true".to_string()),
            (
                "ACTIONS_ID_TOKEN_REQUEST_URL".to_string(),
                format!("{}/token", self.url),
            ),
            (
                "ACTIONS_ID_TOKEN_REQUEST_TOKEN".to_string(),
                "request-token".to_string(),
            ),
            ("GITHUB_REPOSITORY".to_string(), repository.to_string()),
            ("GITHUB_TOKEN".to_string(), "github-token".to_string()),
            ("GITHUB_API_URL".to_string(), self.url.clone()),
            ("GITHUB_REF_NAME".to_string(), ref_name.to_string()),
        ];
        if let Some(head) = head_ref {
            env.push(("GITHUB_HEAD_REF".to_string(), head.to_string()));
        }
        env
    }
}

// ── Forgejo and the canon server ──

/// Forgejo, the canon server and the GitHub stand-in, under one temporary directory; all stop when it drops.
pub struct Remote {
    pub dir: TempDir,
    pub forgejo_url: String,
    pub server_url: String,
    pub github: Github,
    pub config: PathBuf,
    server_bin: PathBuf,
    forgejo_bin: PathBuf,
    forgejo: Option<Child>,
    server: Option<Child>,
    passwords: BTreeMap<String, String>,
    /// The server's stderr: one JSON line per `tokens.create`.
    pub server_log: PathBuf,
}

impl Drop for Remote {
    fn drop(&mut self) {
        for child in [self.server.as_mut(), self.forgejo.as_mut()]
            .into_iter()
            .flatten()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The `forgejo` binary the tests run.
pub fn forgejo_bin() -> PathBuf {
    if let Some(path) = std::env::var_os("CANON_TEST_FORGEJO").filter(|path| !path.is_empty()) {
        return PathBuf::from(path);
    }
    let found = std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join("forgejo"))
            .find(|path| path.is_file())
    });
    found.expect("these tests run a local Forgejo 17: put the `forgejo` binary on PATH or name it in CANON_TEST_FORGEJO")
}

impl Remote {
    /// Start everything: Forgejo with its admin user, `canon-server prepare`, the members of `acme`, and `canon-server serve`.
    pub fn start(server_bin: &Path) -> Remote {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let forgejo_bin = forgejo_bin();
        let (forgejo_port, server_port) = (free_port(), free_port());
        let forgejo_url = format!("http://127.0.0.1:{forgejo_port}");
        let server_url = format!("http://127.0.0.1:{server_port}");
        let github = Github::start();
        let mut remote = Remote {
            config: dir.path().join("canon-server.yaml"),
            server_log: dir.path().join("canon-server.log"),
            dir,
            forgejo_url,
            server_url,
            github,
            server_bin: server_bin.to_path_buf(),
            forgejo_bin,
            forgejo: None,
            server: None,
            passwords: BTreeMap::new(),
        };
        remote.write_forgejo_config(forgejo_port);
        remote.start_forgejo();
        let admin_password = remote.make_admin();
        remote
            .passwords
            .insert(ADMIN.to_string(), admin_password.clone());
        std::fs::write(
            &remote.config,
            format!(
                "url: {}\nforgejo:\n  url: {}\n  adminTokenFile: {}\n  ciAccount: {CI_ACCOUNT}\n  landAccount: {LAND_ACCOUNT}\nowners: [{OWNER}]\nci: [{{kind: github-actions}}]\ntokenTtl: 1h\nenableTokenTtl: 10m\n",
                remote.server_url,
                remote.forgejo_url,
                remote.dir.path().join("admin-token").display()
            ),
        )
        .expect("write the server settings");
        let prepared = remote.server_command(&[
            "prepare",
            "--admin-user",
            ADMIN,
            "--admin-password-file",
            &remote.password_file(ADMIN).display().to_string(),
        ]);
        assert!(
            prepared.status.success(),
            "canon-server prepare: {}",
            String::from_utf8_lossy(&prepared.stderr)
        );
        remote.make_user(ALICE);
        remote.make_user(BOB);
        let team = remote.owners_team(OWNER);
        let (status, _) = remote.admin("PUT", &format!("/teams/{team}/members/{ALICE}"), None);
        assert_eq!(status, 204, "alice joins the Owners team of acme");
        let (status, _) = remote.admin(
            "POST",
            &format!("/admin/users/{ADMIN}/orgs"),
            Some(&json!({"username": OTHER_OWNER, "visibility": "private"})),
        );
        assert_eq!(
            status, 201,
            "make the organization the server does not serve"
        );
        remote.start_server();
        remote
    }

    fn write_forgejo_config(&self, port: u16) {
        let root = self.dir.path().join("forgejo");
        for sub in ["custom/conf", "data", "repos", "log"] {
            std::fs::create_dir_all(root.join(sub)).expect("make the Forgejo directories");
        }
        let secret = |kind: &str| {
            let out = Command::new(&self.forgejo_bin)
                .args(["generate", "secret", kind])
                .output()
                .expect("run forgejo generate secret");
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        let ini = format!(
            "APP_NAME = canon-test\nRUN_MODE = prod\nWORK_PATH = {root}\n[server]\nHTTP_ADDR = 127.0.0.1\nHTTP_PORT = {port}\nDOMAIN = 127.0.0.1\nROOT_URL = http://127.0.0.1:{port}/\nDISABLE_SSH = true\nOFFLINE_MODE = true\nLFS_START_SERVER = false\n[database]\nDB_TYPE = sqlite3\nPATH = {root}/data/forgejo.db\n[repository]\nROOT = {root}/repos\nDEFAULT_BRANCH = main\nDISABLED_REPO_UNITS = repo.issues,repo.ext_issues,repo.pulls,repo.wiki,repo.ext_wiki,repo.projects,repo.packages,repo.actions,repo.releases\nDEFAULT_REPO_UNITS = repo.code\n[security]\nINSTALL_LOCK = true\nSECRET_KEY = {}\nINTERNAL_TOKEN = {}\n[oauth2]\nJWT_SECRET = {}\n[service]\nDISABLE_REGISTRATION = true\nREQUIRE_SIGNIN_VIEW = true\n[log]\nMODE = file\nLEVEL = Info\nROOT_PATH = {root}/log\nlogger.access.MODE = file\n[actions]\nENABLED = false\n[mailer]\nENABLED = false\n",
            secret("SECRET_KEY"),
            secret("INTERNAL_TOKEN"),
            secret("JWT_SECRET"),
            root = root.display(),
        );
        std::fs::write(root.join("custom/conf/app.ini"), ini).expect("write app.ini");
    }

    fn forgejo_command(&self) -> Command {
        let root = self.dir.path().join("forgejo");
        let mut command = Command::new(&self.forgejo_bin);
        command
            .env("FORGEJO_WORK_DIR", &root)
            .env("FORGEJO_CUSTOM", root.join("custom"))
            .current_dir(&root);
        command
    }

    /// Start Forgejo (again, after [`Remote::stop_forgejo`]) and wait for its API.
    pub fn start_forgejo(&mut self) {
        let config = self.dir.path().join("forgejo/custom/conf/app.ini");
        let log =
            std::fs::File::create(self.dir.path().join("forgejo.out")).expect("the Forgejo log");
        let child = self
            .forgejo_command()
            .args(["web", "--config"])
            .arg(&config)
            .stdout(log.try_clone().expect("log"))
            .stderr(log)
            .spawn()
            .expect("start forgejo");
        self.forgejo = Some(child);
        // the public health check: with `REQUIRE_SIGNIN_VIEW` (the chart's setting) `/api/v1/version` is 403 to an anonymous call
        let url = format!("{}/api/healthz", self.forgejo_url);
        let log = self.dir.path().join("forgejo.out");
        wait_until("Forgejo", Duration::from_secs(90), &log, || {
            agent()
                .get(&url)
                .call()
                .is_ok_and(|response| response.status().as_u16() == 200)
        });
    }

    /// Stop Forgejo; the canon server keeps running and answers `UPSTREAM_UNAVAILABLE`.
    pub fn stop_forgejo(&mut self) {
        if let Some(mut child) = self.forgejo.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Start the canon server (again, after [`Remote::stop_server`]) and wait for `server.get`.
    pub fn start_server(&mut self) {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.server_log)
            .expect("the server log");
        let listen = self.server_url.trim_start_matches("http://").to_string();
        let child = Command::new(&self.server_bin)
            .args(["serve", "--config"])
            .arg(&self.config)
            .args(["--listen", &listen])
            .env("CANON_SERVER_TEST_OIDC_ISSUER", &self.github.url)
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .expect("start canon-server");
        self.server = Some(child);
        let url = format!("{}/v1/server", self.server_url);
        // listening is ready: `server.get` answering is what the tests check
        wait_until(
            "the canon server",
            Duration::from_secs(30),
            &self.server_log,
            || agent().get(&url).call().is_ok(),
        );
    }

    /// Stop the canon server: a client then finds nobody answering (`REMOTE_UNAVAILABLE`).
    pub fn stop_server(&mut self) {
        if let Some(mut child) = self.server.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Run `canon-server <args> --config <settings>`.
    pub fn server_command(&self, args: &[&str]) -> Output {
        let (command, rest) = args.split_first().expect("a subcommand");
        Command::new(&self.server_bin)
            .arg(command)
            .arg("--config")
            .arg(&self.config)
            .args(rest)
            .env("CANON_SERVER_TEST_OIDC_ISSUER", &self.github.url)
            .output()
            .expect("run canon-server")
    }

    fn password_file(&self, user: &str) -> PathBuf {
        self.dir.path().join(format!("{user}.password"))
    }

    fn make_admin(&self) -> String {
        let password = format!("pw-{}", free_port());
        std::fs::write(self.password_file(ADMIN), &password).expect("write the admin password");
        let config = self.dir.path().join("forgejo/custom/conf/app.ini");
        let out = self
            .forgejo_command()
            .args([
                "admin",
                "user",
                "create",
                "--admin",
                "--username",
                ADMIN,
                "--password",
                &password,
                "--email",
                "admin@example.test",
                "--must-change-password=false",
                "--config",
            ])
            .arg(&config)
            .output()
            .expect("run forgejo admin user create");
        assert!(
            out.status.success(),
            "forgejo admin user create: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        password
    }

    /// A Forgejo API call as the instance admin (basic authentication).
    pub fn admin(&self, method: &str, path: &str, body: Option<&Value>) -> (u16, Value) {
        let auth = basic(ADMIN, &self.passwords[ADMIN]);
        http(
            method,
            &format!("{}/api/v1{path}", self.forgejo_url),
            &[("Authorization", &auth)],
            body,
        )
    }

    fn make_user(&mut self, user: &str) {
        let password = format!("pw-{user}-{}", free_port());
        let (status, body) = self.admin("POST", "/admin/users", Some(&json!({"username": user, "email": format!("{user}@example.test"), "password": password, "must_change_password": false})));
        assert_eq!(status, 201, "make {user}: {body}");
        self.passwords.insert(user.to_string(), password);
    }

    fn owners_team(&self, org: &str) -> u64 {
        let (status, teams) = self.admin("GET", &format!("/orgs/{org}/teams"), None);
        assert_eq!(status, 200, "{teams}");
        teams
            .as_array()
            .into_iter()
            .flatten()
            .find(|team| team["name"] == "Owners")
            .and_then(|team| team["id"].as_u64())
            .expect("the Owners team")
    }

    /// A personal Forgejo token of `user` with `scopes`, as `remote login --token-stdin` takes one.
    pub fn user_token(&self, user: &str, scopes: &[&str]) -> String {
        let auth = basic(user, &self.passwords[user]);
        let name = format!("t{}", free_port());
        let (status, body) = http(
            "POST",
            &format!("{}/api/v1/users/{user}/tokens", self.forgejo_url),
            &[("Authorization", &auth)],
            Some(&json!({"name": name, "scopes": scopes})),
        );
        assert_eq!(status, 201, "a token of {user}: {body}");
        body["sha1"].as_str().expect("the token value").to_string()
    }

    /// Delete every personal token of `user`: a credential made with one of them is then refused by git.
    pub fn revoke_tokens(&self, user: &str) {
        let auth = basic(user, &self.passwords[user]);
        let url = format!("{}/api/v1/users/{user}/tokens", self.forgejo_url);
        let (status, tokens) = http("GET", &url, &[("Authorization", &auth)], None);
        assert_eq!(status, 200, "the tokens of {user}: {tokens}");
        for token in tokens.as_array().into_iter().flatten() {
            let (status, body) = http(
                "DELETE",
                &format!("{url}/{}", token["id"]),
                &[("Authorization", &auth)],
                None,
            );
            assert_eq!(status, 204, "delete a token of {user}: {body}");
        }
    }

    /// The canon server's `atip/2` call `method path` with `headers` and `body`.
    pub fn call(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<&Value>,
    ) -> (u16, Value) {
        http(
            method,
            &format!("{}/v1{path}", self.server_url),
            headers,
            body,
        )
    }

    /// The records repository `owner/name` as Forgejo holds it, `None` when there is none.
    pub fn records_repo(&self, owner: &str, name: &str) -> Option<Value> {
        let (status, body) = self.admin("GET", &format!("/repos/{owner}/{name}"), None);
        (status == 200).then_some(body)
    }

    /// The commit at the tip of `branch` of `owner/name`: `(sha, message)`.
    pub fn tip(&self, owner: &str, name: &str, branch: &str) -> Option<(String, String)> {
        let (status, body) = self.admin(
            "GET",
            &format!(
                "/repos/{owner}/{name}/branches/{}",
                branch.replace('/', "%2F")
            ),
            None,
        );
        (status == 200).then(|| {
            (
                body["commit"]["id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                body["commit"]["message"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            )
        })
    }

    /// The branches of `owner/name`.
    pub fn branches(&self, owner: &str, name: &str) -> Vec<String> {
        let (_, body) = self.admin(
            "GET",
            &format!("/repos/{owner}/{name}/branches?limit=50"),
            None,
        );
        body.as_array()
            .into_iter()
            .flatten()
            .filter_map(|branch| branch["name"].as_str().map(str::to_string))
            .collect()
    }

    /// The `tokens.create` lines of the server's log.
    pub fn exchanges(&self) -> Vec<Value> {
        std::fs::read_to_string(&self.server_log)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|line| line["event"] == "tokens.create")
            .collect()
    }

    /// The git URL of the records repository `owner/name`, with `user:token` in it, for a push made by hand.
    pub fn git_url(&self, owner: &str, name: &str, user: &str, token: &str) -> String {
        format!(
            "{}/{owner}/{name}.git",
            self.forgejo_url
                .replacen("http://", &format!("http://{user}:{token}@"), 1)
        )
    }

    /// The access log lines Forgejo wrote for git's HTTP requests to `owner/name` (`/info/refs`, `git-upload-pack`,
    /// `git-receive-pack`).
    pub fn git_requests(&self, owner: &str, name: &str) -> Vec<String> {
        let log = std::fs::read_to_string(self.dir.path().join("forgejo/log/access.log"))
            .unwrap_or_default();
        let path = format!("/{owner}/{name}.git/");
        log.lines()
            .filter(|line| line.contains(&path))
            .map(str::to_string)
            .collect()
    }
}
