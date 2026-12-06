//! `canon remote` end to end against a local Forgejo 17 and the canon server (F2 to F7 of `canon-0-51-remote-mode`): a
//! product repository whose `origin` is `https://github.com/acme/widget.git` (an `insteadOf` rule points git at a bare
//! repository in the temporary directory), moved to remote mode, written on a branch, landed by its CI, synced, published,
//! moved back and archived. These tests run Forgejo, so they are `#[ignore]`d in the default run; CI's `remote` step runs
//! them with `--ignored` (see `.github/workflows/test.yml`).

#[path = "support/hermetic.rs"]
mod hermetic;
#[path = "../../canon-server/tests/support/remote_env.rs"]
mod remote_env;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use remote_env::{Job, Remote, ALICE, CI_ACCOUNT, LAND_ACCOUNT, OWNER};
use serde_json::{json, Value};
use tempfile::TempDir;

const PRODUCT: &str = "https://github.com/acme/widget.git";
const FEATURE: &str = ".canon/specs/kind=feature/area=cart/add.feature";
const FEATURE_TEXT: &str = "Feature: cart add\n  # canon: {\"schema\":1,\"at\":\"2026-12-01T00:00:00Z\",\"actor\":{\"agent_id\":\"canon\"}}\n\n  # canon: {\"schema\":1,\"at\":\"2026-12-01T00:00:00Z\",\"actor\":{\"agent_id\":\"canon\"}}\n  @cart.add.01\n  Scenario: Adding an item puts it in the cart\n    When the shopper adds an item\n    Then the cart holds that item\n\n  # canon: {\"schema\":1,\"at\":\"2026-12-01T00:00:00Z\",\"actor\":{\"agent_id\":\"canon\"}}\n  @cart.add.02\n  Scenario: Adding an item twice raises its quantity\n    When the shopper adds the same item twice\n    Then the cart holds that item with quantity two\n";

/// The `canon-server` binary next to `canon`: both are built for a run that names both packages.
fn server_bin() -> PathBuf {
    let canon = Path::new(env!("CARGO_BIN_EXE_canon"));
    let server = canon.with_file_name("canon-server");
    assert!(server.is_file(), "{} is not built: run these tests with `cargo test -p canon-server -p canon-cli`", server.display());
    server
}

/// A product repository on its default branch, with its `origin` (a bare repository) and a home of its own (git's
/// settings, canon's credentials file), and the remote side.
struct Product {
    remote: Remote,
    home: TempDir,
    origin: PathBuf,
    work: PathBuf,
}

fn text(out: &Output) -> String {
    format!("exit {:?}\nstdout: {}\nstderr: {}", out.status.code(), String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn envelope(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("not one JSON document ({e}): {}", text(out)))
}

fn error_of(out: &Output) -> (i32, String, Option<String>) {
    let document = envelope(out);
    (out.status.code().unwrap_or(-1), document["error"]["code"].as_str().unwrap_or_default().to_string(), document["error"]["reason"].as_str().map(str::to_string))
}

impl Product {
    fn new() -> Product {
        let remote = Remote::start(&server_bin());
        let home = tempfile::tempdir().expect("a home");
        let origin = home.path().join("origin.git");
        let work = home.path().join("widget");
        std::fs::write(
            home.path().join(".gitconfig"),
            format!(
                "[user]\n\tname = Dev\n\temail = dev@example.test\n[init]\n\tdefaultBranch = main\n[url \"file://{}\"]\n\tinsteadOf = {PRODUCT}\n[protocol \"file\"]\n\tallow = always\n",
                origin.display()
            ),
        )
        .expect("git settings");
        let product = Product { remote, home, origin, work };
        product.git(product.home.path(), &["init", "-q", "--bare", "-b", "main", product.origin.to_str().expect("UTF-8")]);
        product.git(product.home.path(), &["clone", "-q", PRODUCT, "widget"]);
        // the repository as `canon init` and a first evidence record leave it, committed and pushed
        let init = product.canon(&product.work, &["init", "--no-agents-md", "--no-policy"]);
        assert!(init.status.success(), "{}", text(&init));
        std::fs::create_dir_all(product.work.join(".canon/specs/kind=feature/area=cart")).expect("specs");
        std::fs::write(product.work.join(FEATURE), FEATURE_TEXT).expect("the feature");
        let synced = product.canon(&product.work, &["inventory", "sync", "--json"]);
        assert!(synced.status.success(), "{}", text(&synced));
        let gitignore = std::fs::read_to_string(product.work.join(".gitignore")).unwrap_or_default();
        std::fs::write(product.work.join(".gitignore"), format!("target/\n{gitignore}")).expect(".gitignore with a line outside .canon/");
        // evidence names the commit it was taken at: the product is committed first
        product.git(&product.work, &["add", "-A"]);
        product.git(&product.work, &["commit", "-q", "-m", "the product"]);
        let added = product.evidence(&product.work, "cart.add.01", "cargo test cart_add");
        assert!(added.status.success(), "{}", text(&added));
        product.git(&product.work, &["add", "-A"]);
        product.git(&product.work, &["commit", "-q", "-m", "its records"]);
        product.git(&product.work, &["push", "-q", "origin", "main"]);
        product.git(&product.work, &["remote", "set-head", "origin", "main"]);
        product
    }

    fn env(&self, command: &mut Command) {
        let config = self.home.path().join("config");
        command.env("HOME", self.home.path()).env("XDG_CONFIG_HOME", &config).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_TERMINAL_PROMPT", "0");
        for name in ["GITHUB_ACTIONS", "CI", "GITHUB_HEAD_REF", "GITHUB_REF_NAME", "GITHUB_REPOSITORY", "GITHUB_TOKEN", "GITHUB_API_URL", "ACTIONS_ID_TOKEN_REQUEST_URL", "ACTIONS_ID_TOKEN_REQUEST_TOKEN", "CANON_GATE_ADVISORY"] {
            command.env_remove(name);
        }
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let mut command = Command::new("git");
        command.args(args).current_dir(dir);
        self.env(&mut command);
        let out = command.output().expect("run git");
        assert!(out.status.success(), "git {args:?}: {}", text(&out));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn canon_in(&self, dir: &Path, args: &[&str], extra: &[(String, String)], stdin: Option<&str>) -> Output {
        let mut command = hermetic::canon();
        command.args(args).current_dir(dir);
        self.env(&mut command);
        command.env("CANON_ACTOR", "impl-agent");
        for (name, value) in extra {
            command.env(name, value);
        }
        match stdin {
            Some(input) => {
                let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("start canon");
                child.stdin.take().expect("stdin").write_all(input.as_bytes()).expect("write stdin");
                child.wait_with_output().expect("canon ends")
            }
            None => command.output().expect("run canon"),
        }
    }

    fn canon(&self, dir: &Path, args: &[&str]) -> Output {
        self.canon_in(dir, args, &[], None)
    }

    fn evidence(&self, dir: &Path, scenario: &str, reference: &str) -> Output {
        self.canon(dir, &["evidence", "add", "--scenario", scenario, "--project", "root", "--class", "test-run", "--ref", reference, "--role", "implementer", "--json"])
    }

    fn login(&self, token: &str) {
        let out = self.canon_in(&self.work, &["remote", "login", "--url", &self.remote.server_url, "--token-stdin", "--json"], &[], Some(token));
        assert!(out.status.success(), "{}", text(&out));
    }

    /// `canon remote enable` previewed, then committed with the preview's digest: the committed answer.
    fn enable(&self) -> Value {
        let preview = self.canon(&self.work, &["remote", "enable", "--url", &self.remote.server_url, "--json"]);
        assert!(preview.status.success(), "{}", text(&preview));
        let digest = envelope(&preview)["data"]["planDigest"].as_str().expect("a planDigest").to_string();
        let done = self.canon(&self.work, &["remote", "enable", "--url", &self.remote.server_url, "--commit", "--plan-digest", &digest, "--json"]);
        assert!(done.status.success(), "{}", text(&done));
        envelope(&done)
    }

    /// Merge `branch` into main the way a pull request's merge commit does, and push main.
    fn merge(&self, branch: &str) -> String {
        self.git(&self.work, &["checkout", "-q", "main"]);
        self.git(&self.work, &["merge", "-q", "--no-ff", "-m", &format!("Merge {branch}"), branch]);
        self.git(&self.work, &["push", "-q", "origin", "main"]);
        self.git(&self.work, &["rev-parse", "HEAD"])
    }

    /// A fresh clone of the product in a CI job's directory, its HEAD detached at `rev`.
    fn ci_clone(&self, name: &str, rev: &str) -> PathBuf {
        let dir = self.home.path().join(name);
        self.git(self.home.path(), &["clone", "-q", PRODUCT, name]);
        self.git(&dir, &["checkout", "-q", "--detach", rev]);
        dir
    }

    /// `(path, blob)` of every file of `rev` in the git repository at `dir`, under `prefix`, without the names in `skip`.
    fn listing(&self, dir: &Path, rev: &str, skip: &[&str]) -> Vec<String> {
        let mut lines: Vec<String> = self.git(dir, &["ls-tree", "-r", rev]).lines().filter_map(|line| line.split_once('\t').map(|(meta, path)| (meta.split_whitespace().nth(2).unwrap_or_default().to_string(), path.to_string()))).filter(|(_, path)| !skip.contains(&path.as_str())).map(|(blob, path)| format!("{path} {blob}")).collect();
        lines.sort();
        lines
    }

    /// A clone of the records repository as the instance admin, at `branch`.
    fn records(&self, branch: &str) -> PathBuf {
        let dir = self.home.path().join(format!("records-{}", remote_env::free_port()));
        let url = format!("{}/{OWNER}/widget.git", self.remote.forgejo_url.replacen("http://", &format!("http://forgejo-admin:{}@", std::fs::read_to_string(self.remote.dir.path().join("forgejo-admin.password")).expect("the admin password").trim()), 1));
        self.git(self.home.path(), &["clone", "-q", "--branch", branch, &url, dir.to_str().expect("UTF-8")]);
        dir
    }

    /// The variables of a CI job of `repository` (see [`remote_env::Github::job_env`]), with a settings directory of the
    /// job's own: a CI runner holds no developer's credentials, only what its `remote exchange` stores.
    fn job_env(&self, repository: &str, head_ref: Option<&str>, ref_name: &str) -> Vec<(String, String)> {
        let mut env = self.remote.github.job_env(repository, head_ref, ref_name);
        env.push(("XDG_CONFIG_HOME".into(), self.home.path().join(format!("ci-config-{}", ref_name.replace('/', "-"))).display().to_string()));
        env
    }

    /// The `info/refs` requests git made to the records repository: `(fetches, pushes)`.
    fn git_requests(&self) -> (usize, usize) {
        let lines = self.remote.git_requests(OWNER, "widget");
        (lines.iter().filter(|line| line.contains("service=git-upload-pack")).count(), lines.iter().filter(|line| line.contains("service=git-receive-pack")).count())
    }
}

/// The run variables `evidence add-all --from-ci` reads besides the job's, for a run on `sha`, and its JUnit report.
fn ci_run(dir: &Path, job: &[(String, String)], sha: &str) -> Vec<(String, String)> {
    std::fs::create_dir_all(dir.join("target/ci")).expect("the report directory");
    std::fs::write(dir.join("target/ci/junit.xml"), r#"<testsuite><testcase name="cart.add.01 adds"/><testcase name="cart.add.02 counts"/></testsuite>"#).expect("the report");
    let mut env = job.to_vec();
    for (name, value) in [("GITHUB_RUN_ID", "7001"), ("GITHUB_RUN_ATTEMPT", "1"), ("GITHUB_SERVER_URL", "https://github.com"), ("GITHUB_SHA", sha), ("GITHUB_WORKFLOW", "test"), ("GITHUB_JOB", "test")] {
        env.push((name.to_string(), value.to_string()));
    }
    env
}

const ADD_ALL: [&str; 15] = ["evidence", "add-all", "--project", "root", "--class", "test-run", "--ref", "cargo test", "--role", "implementer", "--report", "junit:target/ci/junit.xml", "--from-ci", "--actor", "ci-bot"];

fn trailer<'a>(message: &'a str, name: &str) -> Option<&'a str> {
    message.lines().find_map(|line| line.strip_prefix(&format!("{name}: ")))
}

/// F2, F3, F4: the move to remote mode, then the records written on a product branch, one commit per write, and the refusals.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn enable_moves_the_records_and_a_write_on_a_branch_is_one_commit_on_its_records_branch() {
    let mut product = Product::new();
    let alice = product.remote.user_token(ALICE, &["read:user", "write:repository"]);
    product.login(&alice);
    let tracked = product.git(&product.work, &["ls-files", "--", ".canon"]).lines().count();
    let gitignore_before = std::fs::read(product.work.join(".gitignore")).expect(".gitignore");

    // a work tree that is not clean is refused
    std::fs::write(product.work.join("README.md"), "unsaved\n").expect("a dirty file");
    let dirty = product.canon(&product.work, &["remote", "enable", "--url", &product.remote.server_url, "--json"]);
    assert_eq!(error_of(&dirty).1, "REMOTE_WORKTREE_CONFLICT", "{}", text(&dirty));
    std::fs::remove_file(product.work.join("README.md")).expect("clean again");

    // a preview whose product HEAD moved before the commit is stale and makes nothing
    let stale = product.canon(&product.work, &["remote", "enable", "--url", &product.remote.server_url, "--json"]);
    let stale_digest = envelope(&stale)["data"]["planDigest"].as_str().expect("a planDigest").to_string();
    product.git(&product.work, &["commit", "-q", "--allow-empty", "-m", "a commit after the preview"]);
    product.git(&product.work, &["push", "-q", "origin", "main"]);
    let refused = product.canon(&product.work, &["remote", "enable", "--url", &product.remote.server_url, "--commit", "--plan-digest", &stale_digest, "--json"]);
    assert_eq!(error_of(&refused).1, "PLAN_STALE", "{}", text(&refused));
    assert!(product.remote.records_repo(OWNER, "widget").is_none(), "a stale plan makes nothing");
    let head = product.git(&product.work, &["rev-parse", "HEAD"]);

    // the preview counts the files and changes nothing
    let preview = product.canon(&product.work, &["remote", "enable", "--url", &product.remote.server_url, "--json"]);
    assert!(preview.status.success(), "{}", text(&preview));
    assert_eq!(envelope(&preview)["data"]["files"], tracked, "{}", text(&preview));
    assert!(product.remote.records_repo(OWNER, "widget").is_none(), "a preview makes nothing");

    let enabled = product.enable();
    assert_eq!(enabled["data"]["branch"], "canon/enable-remote", "{enabled}");
    let records = product.records("main");
    assert_eq!(
        product.listing(&records, "HEAD", &["canon-layout.json", ".gitignore"]),
        product.listing(&product.work, &format!("{head}:.canon"), &[".gitignore"]),
        "the records repository holds the product's .canon/ file by file"
    );
    assert_eq!(product.git(&product.work, &["status", "--porcelain"]), "", "the move leaves the work tree clean");
    let status = product.canon(&product.work, &["status", "--json"]);
    assert_eq!(envelope(&status)["data"]["storage"]["mode"], "remote", "{}", text(&status));
    let enable_commit = product.git(&product.work, &["log", "-1", "--format=%B"]);
    assert_eq!(trailer(&enable_commit, "Canon-Op"), Some("enable"), "{enable_commit}");
    assert_ne!(std::fs::read(product.work.join(".gitignore")).expect(".gitignore"), gitignore_before, "the enable branch rewrites .gitignore");
    product.merge("canon/enable-remote");

    // the default branch is refused before anything is sent
    let before = product.git_requests();
    let refused = product.evidence(&product.work, "cart.add.02", "cargo test twice");
    assert_eq!(error_of(&refused), (2, "REMOTE_BRANCH_DENIED".into(), Some("DEFAULT_BRANCH".into())), "{}", text(&refused));
    assert_eq!(product.git_requests(), before, "nothing reached the server");

    // a write on a branch: one commit on the records branch of the same name, with its trailers, one fetch and one push
    product.git(&product.work, &["checkout", "-q", "-b", "feature"]);
    let default_tip = product.remote.tip(OWNER, "widget", "main").expect("the default branch");
    let before = product.git_requests();
    let written = product.evidence(&product.work, "cart.add.02", "cargo test twice");
    assert!(written.status.success(), "{}", text(&written));
    let remote_meta = envelope(&written)["meta"]["x-canon"]["remote"].clone();
    assert_eq!((remote_meta["branch"].as_str(), remote_meta["pushed"].as_bool()), (Some("feature"), Some(true)), "{remote_meta}");
    let (after_fetches, after_pushes) = product.git_requests();
    assert_eq!((after_fetches - before.0, after_pushes - before.1), (1, 1), "one fetch and one push");
    let (tip, message) = product.remote.tip(OWNER, "widget", "feature").expect("the records branch feature");
    assert_eq!(Some(tip.as_str()), remote_meta["commit"].as_str());
    assert_eq!(trailer(&message, "Canon-Op"), Some("write"), "{message}");
    assert_eq!(trailer(&message, "Canon-Product-Ref"), Some("refs/heads/feature"), "{message}");
    assert_eq!(trailer(&message, "Canon-Product-Rev"), Some(format!("git:{}", product.git(&product.work, &["rev-parse", "HEAD"])).as_str()), "{message}");
    assert_eq!(trailer(&message, "Canon-Layout"), Some("1"), "{message}");
    assert_eq!(product.remote.tip(OWNER, "widget", "main").expect("main"), default_tip, "the default branch is untouched");

    // the same write again is `unchanged` and pushes nothing
    let again = product.evidence(&product.work, "cart.add.02", "cargo test twice");
    assert!(again.status.success(), "{}", text(&again));
    assert_eq!(envelope(&again)["meta"]["x-canon"]["remote"]["pushed"], false, "{}", text(&again));
    assert_eq!(product.remote.tip(OWNER, "widget", "feature").expect("feature").0, tip);

    // a batch is one commit
    let batch = json!([
        {"scenario": "cart.add.01", "project": "root", "class": "test-run", "ref": "batch one", "role": "implementer"},
        {"scenario": "cart.add.02", "project": "root", "class": "test-run", "ref": "batch two", "role": "implementer"},
    ]);
    let batched = product.canon_in(&product.work, &["evidence", "add", "--input", "-", "--json"], &[], Some(&batch.to_string()));
    assert!(batched.status.success(), "{}", text(&batched));
    let (batch_tip, _) = product.remote.tip(OWNER, "widget", "feature").expect("feature");
    let records = product.records("feature");
    assert_eq!(product.git(&records, &["rev-parse", "HEAD^"]), tip, "the two elements are one commit on top of the last write");

    // the records host down: the write is refused and nothing changes
    let copy_head = product.git(&product.work.join(".canon"), &["rev-parse", "HEAD"]);
    product.remote.stop_forgejo();
    let down = product.evidence(&product.work, "cart.add.01", "while the server is down");
    assert_eq!(error_of(&down).1, "REMOTE_UNAVAILABLE", "{}", text(&down));
    assert_eq!(product.git(&product.work.join(".canon"), &["rev-parse", "HEAD"]), copy_head);
    assert_eq!(product.git(&product.work.join(".canon"), &["status", "--porcelain"]), "", "no file of the copy changed");
    // the gate does not pass on an old copy; the pre-commit hook lets the commit through only when it is advisory
    let gate = product.canon(&product.work, &["gate", "check", "--json"]);
    assert_eq!(error_of(&gate).1, "REMOTE_UNAVAILABLE", "{}", text(&gate));
    let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("../canon-gate/scripts/canon-gate-pre-commit.sh");
    let bin = Path::new(env!("CARGO_BIN_EXE_canon")).parent().expect("the binary's directory").to_path_buf();
    for (advisory, passes) in [("1", true), ("0", false)] {
        let mut command = Command::new("sh");
        command.arg(&hook).current_dir(&product.work);
        product.env(&mut command);
        hermetic::scrub(&mut command);
        command.env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default())).env("CANON_GATE_ADVISORY", advisory);
        let out = command.output().expect("run the hook");
        assert_eq!(out.status.success(), passes, "CANON_GATE_ADVISORY={advisory}: {}", text(&out));
        if !passes {
            assert!(text(&out).contains("REMOTE_UNAVAILABLE") || text(&out).contains("did not answer"), "{}", text(&out));
        }
    }
    product.remote.start_forgejo();
    assert_eq!(product.remote.tip(OWNER, "widget", "feature").expect("feature").0, batch_tip);

    // what remote mode does not do, and the branches it does not write from
    for args in [&["migrate", "--json"][..], &["purge", "--kind", "run", "--before", "2020-01-01T00:00:00Z", "--json"][..], &["ledger", "compact", "--json"][..], &["artifacts", "prune", "--json"][..]] {
        let out = product.canon(&product.work, args);
        assert_eq!(error_of(&out).1, "REMOTE_OPERATION_UNSUPPORTED", "{args:?}: {}", text(&out));
    }
    assert_eq!(product.git(&product.work.join(".canon"), &["status", "--porcelain"]), "");
    product.git(&product.work, &["checkout", "-q", "-b", "progress/x"]);
    let reserved = product.evidence(&product.work, "cart.add.01", "reserved");
    assert_eq!(error_of(&reserved), (2, "REMOTE_BRANCH_DENIED".into(), Some("RESERVED".into())), "{}", text(&reserved));
    product.git(&product.work, &["checkout", "-q", "--detach", "feature"]);
    let detached = product.evidence(&product.work, "cart.add.01", "detached");
    assert_eq!(error_of(&detached).1, "REMOTE_BRANCH_REQUIRED", "{}", text(&detached));
    product.git(&product.work, &["checkout", "-q", "feature"]);
    let out = product.canon(&product.work, &["remote", "logout", "--url", &product.remote.server_url, "--json"]);
    assert!(out.status.success(), "{}", text(&out));
    let no_credential = product.evidence(&product.work, "cart.add.01", "no credential");
    assert_eq!(error_of(&no_credential).1, "REMOTE_CREDENTIAL_REQUIRED", "{}", text(&no_credential));
}

/// F5, F6: the CI of the default branch exchanges its identity for the land account, lands each merged product commit
/// (`import` for the move, `merge` for a pull request, `empty` for a direct push) and the gate checks it; a pull request's CI
/// reads the records of its head branch.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn the_default_branch_ci_lands_each_merged_commit_and_the_gate_checks_the_land() {
    let product = Product::new();
    let alice = product.remote.user_token(ALICE, &["read:user", "write:repository"]);
    product.login(&alice);
    product.enable();
    // the move's own pull request: its CI writes no records on the reserved branch
    product.git(&product.work, &["push", "-q", "origin", "canon/enable-remote"]);
    let enable_tip = product.git(&product.work, &["rev-parse", "canon/enable-remote"]);
    let move_pr = product.ci_clone("ci-move", &enable_tip);
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/pull/2/merge".into(), event_name: "pull_request".into(), expires_in: 300, audience: None });
    let move_job = ci_run(&move_pr, &product.job_env("acme/widget", Some("canon/enable-remote"), "2/merge"), &enable_tip);
    let exchanged = product.canon_in(&move_pr, &["remote", "exchange", "--from-ci", "--json"], &move_job, None);
    assert!(exchanged.status.success(), "{}", text(&exchanged));
    let mut args = ADD_ALL.to_vec();
    args.push("--json");
    let reserved = product.canon_in(&move_pr, &args, &move_job, None);
    assert_eq!(error_of(&reserved), (2, "REMOTE_BRANCH_DENIED".into(), Some("RESERVED".into())), "{}", text(&reserved));
    let moved = product.merge("canon/enable-remote");

    // the CI job of the push to main: a fresh clone, no copy, HEAD detached
    let ci = product.ci_clone("ci-main", &moved);
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/heads/main".into(), event_name: "push".into(), expires_in: 300, audience: None });
    let job = product.job_env("acme/widget", None, "main");
    let exchanged = product.canon_in(&ci, &["remote", "exchange", "--from-ci", "--json"], &job, None);
    assert!(exchanged.status.success(), "{}", text(&exchanged));
    assert_eq!(envelope(&exchanged)["data"]["account"], LAND_ACCOUNT, "{}", text(&exchanged));
    let landed = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
    assert!(landed.status.success(), "{}", text(&landed));
    let (_, message) = product.remote.tip(OWNER, "widget", "main").expect("main");
    assert_eq!((trailer(&message, "Canon-Op"), trailer(&message, "Canon-Land")), (Some("land"), Some("import")), "{message}");
    assert!(!product.remote.branches(OWNER, "widget").contains(&"canon/enable-remote".to_string()), "the move's branch has no records branch");
    let gate = product.canon_in(&ci, &["gate", "check", "--from-ci", "--json"], &job, None);
    assert!(gate.status.success(), "{}", text(&gate));
    // the default branch's push writes no evidence: its records branch takes only land commits
    let main_run = ci_run(&ci, &job, &moved);
    let denied = product.canon_in(&ci, &args, &main_run, None);
    assert_eq!(error_of(&denied), (2, "REMOTE_BRANCH_DENIED".into(), Some("DEFAULT_BRANCH".into())), "{}", text(&denied));
    let again = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
    assert_eq!(envelope(&again)["data"]["unchanged"], true, "{}", text(&again));

    // a pull request: records written on its branch, its CI reads them, the merge lands them
    product.git(&product.work, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(product.work.join("README.md"), "widget\n").expect("a product change");
    product.git(&product.work, &["add", "README.md"]);
    product.git(&product.work, &["commit", "-q", "-m", "a product change"]);
    product.git(&product.work, &["push", "-q", "origin", "feature"]);
    let written = product.evidence(&product.work, "cart.add.02", "cargo test on the branch");
    assert!(written.status.success(), "{}", text(&written));
    let feature_tip = product.git(&product.work, &["rev-parse", "HEAD"]);
    let pr = product.ci_clone("ci-pr", &feature_tip);
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/pull/1/merge".into(), event_name: "pull_request".into(), expires_in: 300, audience: None });
    let pr_job = product.job_env("acme/widget", Some("feature"), "1/merge");
    let exchanged = product.canon_in(&pr, &["remote", "exchange", "--from-ci", "--json"], &pr_job, None);
    assert_eq!(envelope(&exchanged)["data"]["account"], CI_ACCOUNT, "{}", text(&exchanged));
    let gate = product.canon_in(&pr, &["gate", "check", "--from-ci", "--json"], &pr_job, None);
    assert!(gate.status.success(), "the PR's gate reads the records of feature: {}", text(&gate));
    let pr_run = ci_run(&pr, &pr_job, &feature_tip);
    let recorded = product.canon_in(&pr, &args, &pr_run, None);
    assert!(recorded.status.success(), "{}", text(&recorded));
    assert_eq!(envelope(&recorded)["meta"]["x-canon"]["remote"]["branch"], "feature", "{}", text(&recorded));
    let (tip, message) = product.remote.tip(OWNER, "widget", "feature").expect("the records branch feature");
    assert_eq!(trailer(&message, "Canon-Product-Ref"), Some("refs/heads/feature"), "{message}");
    assert_eq!(envelope(&recorded)["meta"]["x-canon"]["remote"]["commit"], tip.as_str());

    let merged = product.merge("feature");
    product.remote.github.set_pull(&merged, "feature");
    let ci = product.ci_clone("ci-merge", &merged);
    // the pull request job's credential (the CI account) does not write the records default branch
    let pushed = product.canon_in(&ci, &["remote", "land", "--branch", "feature", "--product-rev", &merged, "--json"], &pr_job, None);
    assert_eq!(error_of(&pushed), (1, "REMOTE_PUSH_FAILED".into(), Some("PROTECTED".into())), "the CI account does not write the records default branch: {}", text(&pushed));
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/heads/main".into(), event_name: "push".into(), expires_in: 300, audience: None });
    // without the land the default branch's gate fails on `remote-land`
    let early = product.canon_in(&ci, &["gate", "check", "--from-ci", "--json"], &job, None);
    assert!(!early.status.success(), "{}", text(&early));
    assert!(String::from_utf8_lossy(&early.stdout).contains("remote-land"), "{}", text(&early));
    let landed = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
    assert!(landed.status.success(), "{}", text(&landed));
    let (_, message) = product.remote.tip(OWNER, "widget", "main").expect("main");
    assert_eq!((trailer(&message, "Canon-Land"), trailer(&message, "Canon-Product-Rev")), (Some("merge"), Some(format!("git:{merged}").as_str())), "{message}");
    let gate = product.canon_in(&ci, &["gate", "check", "--from-ci", "--json"], &job, None);
    assert!(gate.status.success(), "{}", text(&gate));

    // a direct push to main with no records: an `empty` land, and the integrity check holds
    std::fs::write(product.work.join("README.md"), "widget, direct\n").expect("a direct change");
    product.git(&product.work, &["commit", "-q", "-am", "a direct push"]);
    product.git(&product.work, &["push", "-q", "origin", "main"]);
    let direct = product.git(&product.work, &["rev-parse", "HEAD"]);
    let ci = product.ci_clone("ci-direct", &direct);
    let landed = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
    assert!(landed.status.success(), "{}", text(&landed));
    let (_, message) = product.remote.tip(OWNER, "widget", "main").expect("main");
    assert_eq!(trailer(&message, "Canon-Land"), Some("empty"), "{message}");
    let gate = product.canon_in(&ci, &["gate", "check", "--from-ci", "--json"], &job, None);
    assert!(gate.status.success(), "{}", text(&gate));
}

/// F7: the move back leaves the product's `.canon/` and `.gitignore` as they were before the move; the records repository is
/// archived, never deleted, once the move back is merged.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn disable_puts_the_records_back_and_archive_follows_its_merge() {
    let product = Product::new();
    let alice = product.remote.user_token(ALICE, &["read:user", "write:repository"]);
    product.login(&alice);
    let head = product.git(&product.work, &["rev-parse", "HEAD"]);
    let canon_before = product.listing(&product.work, &format!("{head}:.canon"), &[]);
    let gitignore_before = std::fs::read(product.work.join(".gitignore")).expect(".gitignore");
    product.enable();
    let moved = product.merge("canon/enable-remote");
    let ci = product.ci_clone("ci-main", &moved);
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/heads/main".into(), event_name: "push".into(), expires_in: 300, audience: None });
    let job = product.job_env("acme/widget", None, "main");
    let exchanged = product.canon_in(&ci, &["remote", "exchange", "--from-ci", "--json"], &job, None);
    assert!(exchanged.status.success(), "{}", text(&exchanged));
    let landed = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
    assert!(landed.status.success(), "{}", text(&landed));
    product.git(&product.work, &["pull", "-q", "origin", "main"]);

    // a records branch ahead of the default branch would be left behind
    product.git(&product.work, &["checkout", "-q", "-b", "open-work"]);
    let written = product.evidence(&product.work, "cart.add.02", "on a branch that is not merged");
    assert!(written.status.success(), "{}", text(&written));
    product.git(&product.work, &["checkout", "-q", "main"]);
    let sync = product.canon(&product.work, &["remote", "sync", "--json"]);
    assert!(sync.status.success(), "{}", text(&sync));
    let conflict = product.canon(&product.work, &["remote", "disable", "--json"]);
    assert_eq!(error_of(&conflict).1, "REMOTE_RECORDS_CONFLICT", "{}", text(&conflict));
    assert!(String::from_utf8_lossy(&conflict.stdout).contains("open-work"), "{}", text(&conflict));
    let (status, _) = product.remote.admin("DELETE", &format!("/repos/{OWNER}/widget/branches/open-work"), None);
    assert_eq!(status, 204);

    // archive before the move back is merged
    let early = product.canon(&product.work, &["remote", "archive", "--url", &product.remote.server_url, "--json"]);
    assert_eq!(error_of(&early).1, "REMOTE_MODE_CONFLICT", "{}", text(&early));

    let preview = product.canon(&product.work, &["remote", "disable", "--json"]);
    assert!(preview.status.success(), "{}", text(&preview));
    let digest = envelope(&preview)["data"]["planDigest"].as_str().expect("a planDigest").to_string();
    let records_tip = product.remote.tip(OWNER, "widget", "main").expect("main");
    let done = product.canon(&product.work, &["remote", "disable", "--commit", "--plan-digest", &digest, "--json"]);
    assert!(done.status.success(), "{}", text(&done));
    assert_eq!(product.remote.tip(OWNER, "widget", "main").expect("main"), records_tip, "disable alone does not change the server");
    let branch_head = product.git(&product.work, &["rev-parse", "HEAD"]);
    let canon_after = product.listing(&product.work, &format!("{branch_head}:.canon"), &[]);
    assert_eq!(canon_after, canon_before, "the tracked .canon/ is back as it was before the move");
    assert_eq!(std::fs::read(product.work.join(".gitignore")).expect(".gitignore"), gitignore_before, "the bytes of .gitignore are back");

    product.merge("canon/disable-remote");
    let archived = product.canon(&product.work, &["remote", "archive", "--url", &product.remote.server_url, "--json"]);
    assert!(archived.status.success(), "{}", text(&archived));
    let digest = envelope(&archived)["data"]["planDigest"].as_str().expect("a planDigest").to_string();
    let archived = product.canon(&product.work, &["remote", "archive", "--url", &product.remote.server_url, "--commit", "--plan-digest", &digest, "--json"]);
    assert!(archived.status.success(), "{}", text(&archived));
    let repo = product.remote.records_repo(OWNER, "widget").expect("archived, not deleted");
    assert_eq!(repo["archived"], true, "{repo}");
    let missing = product.canon(&product.work, &["remote", "archive", "--url", &product.remote.server_url, "--product", "github.com/acme/nothing", "--json"]);
    let digest = envelope(&missing)["data"]["planDigest"].as_str().map(str::to_string);
    let missing = match digest {
        Some(digest) => product.canon(&product.work, &["remote", "archive", "--url", &product.remote.server_url, "--product", "github.com/acme/nothing", "--commit", "--plan-digest", &digest, "--json"]),
        None => missing,
    };
    assert_eq!(error_of(&missing).1, "REPOSITORY_NOT_FOUND", "{}", text(&missing));
}

/// F4: a product branch's records stay on its records branch; `remote sync` brings in the default branch's new land commits
/// once (`unchanged` the second time); a file changed by hand is one `remote publish` commit; a draft that the update would
/// overwrite stops the sync.
#[test]
#[ignore = "runs a local Forgejo 17; CI's remote step runs it with --ignored"]
fn sync_brings_in_new_land_commits_once_and_publish_sends_hand_edits() {
    let product = Product::new();
    let alice = product.remote.user_token(ALICE, &["read:user", "write:repository"]);
    product.login(&alice);
    product.enable();
    let moved = product.merge("canon/enable-remote");
    product.remote.github.set_job(Job { repository: "acme/widget".into(), git_ref: "refs/heads/main".into(), event_name: "push".into(), expires_in: 300, audience: None });
    let job = product.job_env("acme/widget", None, "main");
    let land = |rev: &str, name: &str| {
        let ci = product.ci_clone(name, rev);
        // the default branch's workflow: `exchange`, then `land`, in one job
        let exchanged = product.canon_in(&ci, &["remote", "exchange", "--from-ci", "--json"], &job, None);
        assert!(exchanged.status.success(), "{}", text(&exchanged));
        let landed = product.canon_in(&ci, &["remote", "land", "--from-ci", "--json"], &job, None);
        assert!(landed.status.success(), "{}", text(&landed));
    };
    land(&moved, "ci-move");

    // a developer on `feature`; another branch is merged and landed meanwhile
    product.git(&product.work, &["checkout", "-q", "-b", "feature"]);
    let mine = product.evidence(&product.work, "cart.add.02", "mine");
    assert!(mine.status.success(), "{}", text(&mine));
    assert!(!product.listing(&product.records("main"), "HEAD", &[]).iter().any(|line| line.contains("cart.add.02")), "the default branch does not hold the branch's records");
    product.git(&product.work, &["checkout", "-q", "-b", "other", "main"]);
    let theirs = product.evidence(&product.work, "cart.add.01", "theirs");
    assert!(theirs.status.success(), "{}", text(&theirs));
    product.git(&product.work, &["commit", "-q", "--allow-empty", "-m", "other's change"]);
    let merged = product.merge("other");
    product.remote.github.set_pull(&merged, "other");
    land(&merged, "ci-other");

    product.git(&product.work, &["checkout", "-q", "feature"]);
    product.git(&product.work, &["merge", "-q", "--no-edit", "main"]);
    let synced = product.canon(&product.work, &["remote", "sync", "--json"]);
    assert!(synced.status.success(), "{}", text(&synced));
    assert_ne!(envelope(&synced)["data"]["unchanged"], true, "{}", text(&synced));
    let (_, message) = product.remote.tip(OWNER, "widget", "feature").expect("feature");
    assert_eq!(trailer(&message, "Canon-Op"), Some("sync"), "{message}");
    let again = product.canon(&product.work, &["remote", "sync", "--json"]);
    assert_eq!(envelope(&again)["data"]["unchanged"], true, "{}", text(&again));

    // a hand edit is one publish commit, and a second publish has nothing to send
    std::fs::write(product.work.join(".canon/notes.md"), "a note written by hand\n").expect("a hand edit");
    let published = product.canon(&product.work, &["remote", "publish", "--json"]);
    assert!(published.status.success(), "{}", text(&published));
    let (_, message) = product.remote.tip(OWNER, "widget", "feature").expect("feature");
    assert_eq!(trailer(&message, "Canon-Op"), Some("publish"), "{message}");
    let again = product.canon(&product.work, &["remote", "publish", "--json"]);
    assert_eq!(envelope(&again)["data"]["unchanged"], true, "{}", text(&again));

    // someone else changes the same file on the server; the local draft of it stops the sync and stays
    let other = product.home.path().join("widget-2");
    product.git(&product.work, &["push", "-q", "origin", "feature"]);
    product.git(product.home.path(), &["clone", "-q", PRODUCT, "widget-2"]);
    product.git(&other, &["checkout", "-q", "feature"]);
    let made = product.canon(&other, &["remote", "sync", "--json"]);
    assert!(made.status.success(), "{}", text(&made));
    std::fs::write(other.join(".canon/notes.md"), "their version\n").expect("their edit");
    let theirs = product.canon(&other, &["remote", "publish", "--json"]);
    assert!(theirs.status.success(), "{}", text(&theirs));
    std::fs::write(product.work.join(".canon/notes.md"), "my unpublished version\n").expect("my draft");
    let stopped = product.canon(&product.work, &["remote", "sync", "--json"]);
    assert_eq!(error_of(&stopped).1, "REMOTE_DRAFT_CONFLICT", "{}", text(&stopped));
    assert_eq!(std::fs::read_to_string(product.work.join(".canon/notes.md")).expect("the draft"), "my unpublished version\n", "the draft is not overwritten");
}
