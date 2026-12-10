//! `canon-server` against a local Forgejo 17 (F1 and F5 of `canon-0-51-remote-mode`): `prepare` run twice, `check`, the rules
//! of `tokens.create` for both callers, the narrowed token, the sweep, and the server's errors. These tests run Forgejo, so
//! they are `#[ignore]`d in the default run; CI's `remote` step runs them with `--ignored` (see `.github/workflows/test.yml`).

#[path = "support/remote_env.rs"]
mod remote_env;

use std::path::Path;
use std::process::Command;

use remote_env::{Job, Remote, ADMIN, ALICE, BOB, CI_ACCOUNT, LAND_ACCOUNT, OTHER_OWNER, OWNER};
use serde_json::{json, Value};

const SERVER: &str = env!("CARGO_BIN_EXE_canon-server");

fn start() -> Remote {
    Remote::start(Path::new(SERVER))
}

fn git(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", dir)
        .output()
        .expect("run git")
}

/// Push one new commit on `branch` of `owner/name` as `user` with `token`: git's exit status and stderr.
fn push(
    remote: &Remote,
    owner: &str,
    name: &str,
    user: &str,
    token: &str,
    branch: &str,
) -> (bool, String) {
    let work = tempfile::tempdir().expect("a work tree");
    let dir = work.path();
    assert!(git(dir, &["init", "-q", "-b", branch]).status.success());
    std::fs::write(
        dir.join("note.txt"),
        format!("{branch} {}", remote_env::free_port()),
    )
    .expect("write");
    for args in [
        &["add", "note.txt"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.test",
            "commit",
            "-q",
            "-m",
            "a note",
        ][..],
    ] {
        assert!(git(dir, args).status.success());
    }
    let url = remote.git_url(owner, name, user, token);
    // a fetch first: the push then adds the note on top of what the branch holds
    let _ = git(dir, &["fetch", "-q", &url, branch]);
    let base = git(dir, &["rev-parse", "FETCH_HEAD"]);
    if base.status.success() {
        let fetched = String::from_utf8_lossy(&base.stdout).trim().to_string();
        assert!(git(dir, &["reset", "-q", "--soft", &fetched])
            .status
            .success());
        assert!(git(
            dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.test",
                "commit",
                "-q",
                "-m",
                "a note"
            ]
        )
        .status
        .success());
    }
    let out = git(
        dir,
        &["push", "-q", &url, &format!("HEAD:refs/heads/{branch}")],
    );
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn token_create(remote: &Remote, headers: &[(&str, &str)], body: &Value) -> (u16, Value) {
    remote.call("POST", "/tokens", headers, Some(body))
}

fn code(answer: &Value) -> (&str, Option<&str>) {
    (
        answer["error"]["code"].as_str().unwrap_or_default(),
        answer["error"]["reason"].as_str(),
    )
}

fn ci_job(repository: &str, git_ref: &str, event: &str) -> Job {
    Job {
        repository: repository.to_string(),
        git_ref: git_ref.to_string(),
        event_name: event.to_string(),
        expires_in: 300,
        audience: None,
    }
}

/// The names of a Forgejo list (users, organizations, teams, tokens) as the instance admin reads it.
fn names(remote: &Remote, path: &str, field: &str) -> Vec<String> {
    let (status, body) = remote.admin("GET", path, None);
    assert_eq!(status, 200, "{path}: {body}");
    let mut names: Vec<String> = body
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item[field].as_str().map(str::to_string))
        .collect();
    names.sort();
    names
}

/// F1: `prepare` run again adds no account, organization, team or token; with the token file gone the server stays up and `prepare` makes the token again, which the running server takes up;
/// `check` passes and names its six checks.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release051_01_prepare_twice_changes_nothing_a_lost_token_file_is_made_again_and_check_names_six_checks(
) {
    let remote = start();
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(status, 200, "server.get: {answer}");
    assert_eq!(
        (
            answer["data"]["surface"].as_str(),
            answer["data"]["layout"].clone()
        ),
        (Some("v1"), json!([1])),
        "{answer}"
    );
    let state = |remote: &Remote| {
        (
            names(remote, "/admin/users?limit=50", "login"),
            names(remote, "/admin/orgs?limit=50", "username"),
            names(remote, &format!("/orgs/{OWNER}/teams"), "name"),
            names(remote, &format!("/users/{ADMIN}/tokens"), "name"),
        )
    };
    let before = state(&remote);
    assert!(
        before.0.contains(&CI_ACCOUNT.to_string()) && before.0.contains(&LAND_ACCOUNT.to_string()),
        "{before:?}"
    );
    assert!(before.2.contains(&"writers".to_string()), "{before:?}");
    assert_eq!(
        before
            .3
            .iter()
            .filter(|name| *name == "canon-server")
            .count(),
        1,
        "{before:?}"
    );
    let password_file = remote.dir.path().join(format!("{ADMIN}.password"));
    let prepare = [
        "prepare",
        "--admin-user",
        ADMIN,
        "--admin-password-file",
        password_file.to_str().expect("UTF-8"),
    ];
    let again = remote.server_command(&prepare);
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stdout)
    );
    assert_eq!(state(&remote), before, "a second prepare adds nothing");

    let token_file = remote.dir.path().join("admin-token");
    let old_token = std::fs::read_to_string(&token_file).expect("the token file");
    std::fs::remove_file(&token_file).expect("lose the token file");
    // with no token file (a fresh install before its post-install hook) the server is up, and what needs the admin token
    // (server.get too) is UPSTREAM_UNAVAILABLE until prepare writes it, which the running server then takes up
    let alice = remote.user_token(ALICE, &["read:user", "write:repository"]);
    let request = json!({"repository": "acme:widget", "defaultBranch": "main"});
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (503, Some("UPSTREAM_UNAVAILABLE")),
        "server.get without the token file: {answer}"
    );
    let (status, answer) = token_create(&remote, &[("Forgejo-Token", &alice)], &request);
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (503, Some("UPSTREAM_UNAVAILABLE")),
        "{answer}"
    );
    let remade = remote.server_command(&prepare);
    assert!(
        remade.status.success(),
        "{}",
        String::from_utf8_lossy(&remade.stdout)
    );
    let (status, answer) = token_create(&remote, &[("Forgejo-Token", &alice)], &request);
    assert_eq!(
        status, 201,
        "the new token file is read with no restart: {answer}"
    );
    let new_token = std::fs::read_to_string(&token_file).expect("the token file is written again");
    assert_ne!(new_token.trim(), old_token.trim(), "a new token");
    assert_eq!(state(&remote), before, "the token is made again, not added");

    let check = remote.server_command(&["check"]);
    let report: Value = serde_json::from_slice(&check.stdout).expect("check prints JSON");
    assert!(check.status.success(), "{report}");
    let checks: Vec<&str> = report["checks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["name"].as_str())
        .collect();
    assert_eq!(checks, canon_server::check::NAMES, "{report}");
    assert!(
        report["checks"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|check| check["ok"] == true),
        "{report}"
    );
}

/// F1, F5: the two callers of `tokens.create`, the narrowed token and the errors.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release051_02_tokens_create_gives_each_caller_the_account_its_rules_name_and_refuses_the_rest(
) {
    let remote = start();
    let alice = remote.user_token(ALICE, &["read:user", "write:repository"]);
    let bob = remote.user_token(BOB, &["read:user", "write:repository"]);

    // The CI path makes no repository.
    let identity = remote.github.identity(
        &ci_job("acme/widget", "refs/heads/trunk", "push"),
        &remote.server_url,
    );
    let bearer = format!("Bearer {identity}");
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &bearer)],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (404, ("REPOSITORY_NOT_FOUND", None)),
        "{answer}"
    );
    assert!(
        remote.records_repo(OWNER, "widget").is_none(),
        "the CI path made no repository"
    );

    // An organization owner makes it with the default branch asked for, and gets the land account's token.
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": "acme:widget", "defaultBranch": "trunk"}),
    );
    assert_eq!(status, 201, "{answer}");
    assert_eq!(answer["data"]["account"], LAND_ACCOUNT, "{answer}");
    let repo = remote
        .records_repo(OWNER, "widget")
        .expect("the repository is made");
    assert_eq!(repo["default_branch"], "trunk", "{repo}");
    let (_, layout) = remote
        .tip(OWNER, "widget", "trunk")
        .expect("the layout commit");
    assert!(layout.contains("layout"), "{layout}");

    // A Forgejo user outside the Owners team; an owner's token that cannot read its user.
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &bob)],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (403, ("OWNER_DENIED", Some("NOT_ORG_OWNER"))),
        "{answer}"
    );
    let narrow = remote.user_token(ALICE, &["write:repository"]);
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &narrow)],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (401, ("AUTHENTICATION_REQUIRED", Some("INVALID"))),
        "{answer}"
    );
    assert!(
        answer["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("read:user")),
        "{answer}"
    );
    // a writer's token of `write:repository` alone reads the repository through the server
    let (status, answer) = remote.call(
        "GET",
        "/repositories/acme:widget",
        &[("Forgejo-Token", &narrow)],
        None,
    );
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["data"]["defaultBranch"], "trunk", "{answer}");

    // CI on the default branch's push gets the land account; any other job the CI account.
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &bearer)],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(status, 201, "{answer}");
    assert_eq!(answer["data"]["account"], LAND_ACCOUNT, "{answer}");
    let pull = remote.github.identity(
        &ci_job("acme/widget", "refs/pull/7/merge", "pull_request"),
        &remote.server_url,
    );
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {pull}"))],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(status, 201, "{answer}");
    assert_eq!(answer["data"]["account"], CI_ACCOUNT, "{answer}");
    let ci_token = answer["data"]["token"]
        .as_str()
        .expect("a token")
        .to_string();
    let not_default = remote.github.identity(
        &ci_job("acme/widget", "refs/heads/feature", "push"),
        &remote.server_url,
    );
    let (_, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {not_default}"))],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(answer["data"]["account"], CI_ACCOUNT, "{answer}");

    // The narrowed token writes its repository and no other.
    let (status, _) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": "acme:gadget", "defaultBranch": "main"}),
    );
    assert_eq!(status, 201);
    let (pushed, why) = push(&remote, OWNER, "widget", CI_ACCOUNT, &ci_token, "feature");
    assert!(
        pushed,
        "the CI token pushes a branch of its repository: {why}"
    );
    let (pushed, why) = push(&remote, OWNER, "gadget", CI_ACCOUNT, &ci_token, "feature");
    assert!(
        !pushed && why.contains("403"),
        "the CI token is refused by another repository with 403: {why}"
    );
    let (pushed, why) = push(&remote, OWNER, "widget", CI_ACCOUNT, &ci_token, "trunk");
    assert!(
        !pushed,
        "the CI account does not push the protected default branch: {why}"
    );

    // The default branch holds more than the layout commit now: an owner's enable does not write over it.
    let (_, answer) = token_create(
        &remote,
        &[("Authorization", &bearer)],
        &json!({"repository": "acme:widget"}),
    );
    let land_token = answer["data"]["token"]
        .as_str()
        .expect("a land token")
        .to_string();
    let (pushed, why) = push(&remote, OWNER, "widget", LAND_ACCOUNT, &land_token, "trunk");
    assert!(
        pushed,
        "the land account appends to the default branch: {why}"
    );
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (409, ("REPOSITORY_CONFLICT", None)),
        "{answer}"
    );

    // An owner the server does not serve; an identity token for another audience; an expired one.
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": format!("{OTHER_OWNER}:x"), "defaultBranch": "main"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (403, ("OWNER_DENIED", Some("NOT_ALLOWED"))),
        "{answer}"
    );
    assert!(remote.records_repo(OTHER_OWNER, "x").is_none());
    let foreign = remote.github.identity(
        &ci_job("other/x", "refs/heads/main", "push"),
        &remote.server_url,
    );
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {foreign}"))],
        &json!({"repository": "other:x"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (403, ("OWNER_DENIED", Some("NOT_ALLOWED"))),
        "{answer}"
    );
    let mut wrong_audience = ci_job("acme/widget", "refs/heads/trunk", "push");
    wrong_audience.audience = Some("https://elsewhere.example".into());
    let token = remote.github.identity(&wrong_audience, &remote.server_url);
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {token}"))],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (401, ("AUTHENTICATION_REQUIRED", Some("INVALID"))),
        "{answer}"
    );
    let mut expired = ci_job("acme/widget", "refs/heads/trunk", "push");
    expired.expires_in = -60;
    let token = remote.github.identity(&expired, &remote.server_url);
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {token}"))],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (401, ("AUTHENTICATION_REQUIRED", Some("EXPIRED"))),
        "{answer}"
    );

    // Every exchange is a line of the server's log.
    assert!(
        remote
            .exchanges()
            .iter()
            .any(|line| line["account"] == LAND_ACCOUNT && line["result"] == "ok"),
        "{:?}",
        remote.exchanges()
    );
}

/// F1: a token past its expiry is deleted by `sweep`, and git then answers 401.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release051_03_sweep_deletes_an_expired_token_and_git_then_refuses_it() {
    let remote = start();
    let alice = remote.user_token(ALICE, &["read:user", "write:repository"]);
    let (status, _) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": "acme:widget", "defaultBranch": "main"}),
    );
    assert_eq!(status, 201);
    let config = canon_server::config::Config::load(&remote.config).expect("the settings");
    let service = canon_server::service::Service::new(config, "test");
    let past = chrono::Utc::now().timestamp() - 3600;
    let issued = service
        .issue(
            CI_ACCOUNT,
            OWNER,
            "widget",
            std::time::Duration::from_secs(60),
            past,
        )
        .expect("a token that expired an hour ago");
    let token = issued["token"].as_str().expect("the value").to_string();
    let (pushed, why) = push(&remote, OWNER, "widget", CI_ACCOUNT, &token, "feature");
    assert!(
        pushed,
        "Forgejo does not know the expiry in the name: the token works until the sweep: {why}"
    );
    let swept = remote.server_command(&["sweep"]);
    let report: Value = serde_json::from_slice(&swept.stdout).expect("sweep prints JSON");
    assert!(
        report["data"]["deleted"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|name| name == &issued["id"]),
        "{report}"
    );
    let before = remote.git_requests(OWNER, "widget").len();
    let (pushed, why) = push(&remote, OWNER, "widget", CI_ACCOUNT, &token, "feature");
    assert!(!pushed, "the swept token pushes nothing: {why}");
    // git's stderr does not carry the status; Forgejo's access log does
    let after = remote.git_requests(OWNER, "widget");
    let answered = &after[before..];
    assert!(
        !answered.is_empty() && answered.iter().all(|line| line.contains("\" 401 ")),
        "git answers 401 after the sweep: {answered:?}"
    );
}

/// F1: with Forgejo down the server answers `UPSTREAM_UNAVAILABLE` (retryable, 503) and makes nothing.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release051_04_a_forgejo_that_is_down_is_upstream_unavailable_and_nothing_is_made() {
    let mut remote = start();
    let alice = remote.user_token(ALICE, &["read:user", "write:repository"]);
    remote.stop_forgejo();
    let (status, answer) = token_create(
        &remote,
        &[("Forgejo-Token", &alice)],
        &json!({"repository": "acme:widget", "defaultBranch": "main"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (503, ("UPSTREAM_UNAVAILABLE", None)),
        "{answer}"
    );
    assert_eq!(answer["error"]["retryable"], true, "{answer}");
    let identity = remote.github.identity(
        &ci_job("acme/widget", "refs/heads/main", "push"),
        &remote.server_url,
    );
    let (status, answer) = token_create(
        &remote,
        &[("Authorization", &format!("Bearer {identity}"))],
        &json!({"repository": "acme:widget"}),
    );
    assert_eq!(
        (status, code(&answer)),
        (503, ("UPSTREAM_UNAVAILABLE", None)),
        "{answer}"
    );
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(
        (status, code(&answer)),
        (503, ("UPSTREAM_UNAVAILABLE", None)),
        "{answer}"
    );
    remote.start_forgejo();
    assert!(
        remote.records_repo(OWNER, "widget").is_none(),
        "nothing was made"
    );
    let (status, _) = remote.admin("GET", &format!("/users/{CI_ACCOUNT}"), None);
    assert_eq!(status, 200, "the accounts prepare made are still there");
}

/// atip.release052.09 (0.52 F2, ATIP-0037@4.0): every 401 leaves `Accept-Query` out: no credential (`MISSING`), a CI identity
/// token the server refuses before the route (`INVALID`), and a Forgejo token Forgejo refuses in the handler (`INVALID`). A valid
/// token reaches the route.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn atip_release052_09_no_401_carries_accept_query() {
    let remote = start();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let url = format!("{}/v1/repositories/acme:widget", remote.server_url);
    let answer = |header: Option<(&str, &str)>| {
        let request = agent.get(&url);
        let request = match header {
            Some((name, value)) => request.header(name, value),
            None => request,
        };
        let mut response = request.call().expect("the server answers");
        let accept_query = response.headers().get("Accept-Query").is_some();
        let body: Value =
            serde_json::from_str(&response.body_mut().read_to_string().unwrap_or_default())
                .unwrap_or(Value::Null);
        (
            response.status().as_u16(),
            body["error"]["reason"].as_str().map(str::to_string),
            accept_query,
        )
    };
    assert_eq!(answer(None), (401, Some("MISSING".to_string()), false));
    assert_eq!(
        answer(Some(("Authorization", "Bearer not-a-token"))),
        (401, Some("INVALID".to_string()), false)
    );
    assert_eq!(
        answer(Some((
            "Forgejo-Token",
            "0000000000000000000000000000000000000000"
        ))),
        (401, Some("INVALID".to_string()), false)
    );
    // a valid token reaches the route: the repository is not there
    let alice = remote.user_token(ALICE, &["read:user", "write:repository"]);
    assert_eq!(answer(Some(("Forgejo-Token", &alice))).0, 404);
}

/// INC-1634: the chart's Forgejo sets `REQUIRE_SIGNIN_VIEW`, which answers an anonymous `GET /version` with 403; `server.get`
/// (the server's readiness) must still answer, with Forgejo's version, because the server asks with its admin token.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release0522_01_server_get_answers_when_forgejo_requires_sign_in_to_view() {
    let remote = start();
    let (status, anonymous) = remote_env::http(
        "GET",
        &format!("{}/api/v1/version", remote.forgejo_url),
        &[],
        None,
    );
    assert_eq!(
        status, 403,
        "this Forgejo refuses an anonymous /version: {anonymous}"
    );
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(status, 200, "server.get: {answer}");
    assert!(
        answer["data"]["forgejoVersion"]
            .as_str()
            .is_some_and(|version| !version.is_empty()),
        "{answer}"
    );
}

/// The path the chart's readiness probe asks, read from the template (`readinessProbe:` then its `httpGet: {path: …}`).
fn chart_probe_path() -> String {
    let template = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../deploy/chart/canon-remote/templates/deployment.yaml");
    let text = std::fs::read_to_string(&template)
        .unwrap_or_else(|e| panic!("read {}: {e}", template.display()));
    let block = text
        .split_once("readinessProbe:")
        .expect("the chart's deployment has a readinessProbe")
        .1;
    let path = block
        .split_once("path:")
        .expect("the readinessProbe is an httpGet with a path")
        .1;
    path.split([',', '}', '\n'])
        .next()
        .expect("a path")
        .trim()
        .to_string()
}

/// A fresh install before its `prepare` hook: the pod's readiness probe, the path the chart's template names, passes with no
/// credential and no token file, so `helm --wait`, Flux and Argo CD go on to run `prepare`. A probe on a route that needs the token
/// (`/v1/server`, 0.52.1's) would leave the pod unready until a hook that runs only after it is ready.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release0522_02_the_charts_readiness_probe_passes_before_prepare_has_written_the_token() {
    let remote = start();
    std::fs::remove_file(remote.dir.path().join("admin-token")).expect("lose the token file");
    let probe = chart_probe_path();
    let (status, answer) = remote.call(
        "GET",
        probe.strip_prefix("/v1").expect("the probe is a /v1 route"),
        &[],
        None,
    );
    assert_eq!(
        status, 200,
        "the chart's readiness probe {probe} before prepare: {answer}"
    );
}

/// Before `prepare` has written the token, `server.get` is `UPSTREAM_UNAVAILABLE` and names the missing token file and `prepare`; once
/// `prepare` has run it answers, with no restart.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release0522_03_before_prepare_server_get_names_the_missing_token_file() {
    let remote = start();
    std::fs::remove_file(remote.dir.path().join("admin-token")).expect("lose the token file");
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (503, Some("UPSTREAM_UNAVAILABLE")),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("admin token file") && message.contains("prepare"),
        "{answer}"
    );
    let password_file = remote.dir.path().join(format!("{ADMIN}.password"));
    let prepared = remote.server_command(&[
        "prepare",
        "--admin-user",
        ADMIN,
        "--admin-password-file",
        password_file.to_str().expect("UTF-8"),
    ]);
    assert!(
        prepared.status.success(),
        "{}",
        String::from_utf8_lossy(&prepared.stderr)
    );
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(
        status, 200,
        "server.get once prepare has written the token: {answer}"
    );
}

/// The probe does not follow Forgejo: with Forgejo down the probe route still answers 200 (a rollout does not wait on Forgejo, which
/// `GET /v1/server` reports), and `server.get` is `UPSTREAM_UNAVAILABLE`.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn remote_release0522_04_with_forgejo_down_the_probe_passes_and_server_get_is_upstream_unavailable()
{
    let mut remote = start();
    remote.stop_forgejo();
    let probe = chart_probe_path();
    let (status, _) = remote.call(
        "GET",
        probe.strip_prefix("/v1").expect("the probe is a /v1 route"),
        &[],
        None,
    );
    assert_eq!(status, 200, "the probe {probe} with Forgejo down");
    let (status, answer) = remote.call("GET", "/server", &[], None);
    assert_eq!(
        (status, answer["error"]["code"].as_str()),
        (503, Some("UPSTREAM_UNAVAILABLE")),
        "{answer}"
    );
}
