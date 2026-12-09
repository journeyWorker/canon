//! One records write in remote mode (the brief's F3): under the repository write lock, the copy is made ready
//! ([`super::access`]), the leaf writes its files into `.canon/` as in local mode, and before the command answers the
//! files the leaf changed become one commit built in a scratch index (the copy's own index is not used) on the tip of the
//! records branch and pushed. A push the server refuses because another write landed first is built again on the new
//! tip, up to [`ATTEMPTS`] times with a random pause; a refusal by a protection rule is not retried. When the push does
//! not land, the files the leaf wrote are put back as they were, so the copy is unchanged. A draft is never in the
//! commit.
//!
//! [`begin_for_call`] and [`end_for_call`] are `main`'s; [`seal`] is the envelope's ([`crate::json_out`]): a write's
//! success answer carries `meta.x-canon.remote` (the commit and branch), or the push's failure in its place. A batch
//! makes one commit: its children write and push nothing ([`super::BATCH_CHILD_ENV`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::Duration;

use canon_model::remote::{Op, Trailers, LAYOUT};
use canon_store::git::{GitError, ScratchIndex};
use serde_json::{json, Value};

use super::access::{Access, Branching, Need};
use super::copy::Copy;
use super::Class;
use crate::cli_error::{failed, refused, CliError, CliErrorExt as _};

/// How many times a write is pushed before it stops with `RETRIES_EXHAUSTED`.
pub const ATTEMPTS: usize = 8;

/// An open write: what the copy held before the leaf ran.
#[derive(Debug)]
struct Session {
    access: Access,
    command: String,
    json: bool,
    /// The drafts before the leaf ran, with their bytes.
    before: BTreeMap<String, Option<Vec<u8>>>,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
static FAILED: Mutex<Option<u8>> = Mutex::new(None);

/// How a push ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pushed {
    Landed,
    /// Another commit landed first.
    Behind,
    /// A protection rule refused it.
    Protected(String),
    /// 401 or 403.
    Denied(String),
    /// The connection ended without an answer.
    Unconfirmed(String),
}

/// Push `commit` to `branch` of the server.
pub fn push(copy: &Copy, commit: &str, branch: &str) -> Pushed {
    match copy
        .git()
        .args([
            "push",
            "--quiet",
            "origin",
            &format!("{commit}:refs/heads/{branch}"),
        ])
        .run()
    {
        Ok(_) => Pushed::Landed,
        Err(error) => {
            let said = error.stderr_text();
            let lower = said.to_ascii_lowercase();
            if !error.is_exit() {
                Pushed::Unconfirmed(error.to_string())
            } else if (lower.contains("[rejected]")
                && (lower.contains("fetch first") || lower.contains("non-fast-forward")))
                || lower.contains("incorrect old value provided")
            {
                // the second: another push moved the branch between git's read of it and the update (Forgejo's words)
                Pushed::Behind
            } else if lower.contains("protected")
                || lower.contains("pre-receive hook declined")
                || lower.contains("not allowed to push")
                || lower.contains("[remote rejected]")
            {
                Pushed::Protected(said)
            } else if [
                "403",
                "401",
                "authentication failed",
                "could not read username",
                "permission denied",
            ]
            .iter()
            .any(|word| lower.contains(word))
            {
                Pushed::Denied(said)
            } else {
                Pushed::Unconfirmed(said)
            }
        }
    }
}

/// The error of a push that did not land; an unconfirmed one also leads `meta.next` with the steps that tell whether it did.
pub fn push_error(pushed: &Pushed, branch: &str) -> CliError {
    match pushed {
        Pushed::Protected(said) => failed(
            "REMOTE_PUSH_FAILED",
            format!("the server's protection of `{branch}` refused the records commit: {said}"),
        )
        .reason("PROTECTED"),
        Pushed::Denied(said) => failed(
            "REMOTE_PUSH_FAILED",
            format!("the server refused the credential for the push to `{branch}`: {said}"),
        )
        .reason("DENIED"),
        Pushed::Behind => failed(
            "REMOTE_PUSH_INCOMPLETE",
            format!("{ATTEMPTS} pushes to `{branch}` each found another commit landed first"),
        )
        .reason("RETRIES_EXHAUSTED"),
        Pushed::Unconfirmed(said) => {
            unconfirmed_next();
            failed("REMOTE_PUSH_INCOMPLETE", format!("the push to `{branch}` ended without an answer, so whether it landed is unknown: {said}")).reason("UNCONFIRMED")
        }
        Pushed::Landed => failed("INTERNAL", "a landed push reported as a failure"),
    }
}

/// The steps that follow `REMOTE_PUSH_INCOMPLETE` with `UNCONFIRMED` (round-3 F1, approved): `canon status` first (it
/// fetches within two seconds and shows the copy), then `remote.get`, then the same command again.
pub fn unconfirmed_next() {
    let again = std::iter::once("canon".to_string())
        .chain(std::env::args().skip(1))
        .map(|word| crate::shell::quote(&word))
        .collect::<Vec<_>>()
        .join(" ");
    let steps = [
        ("canon status".to_string(), "see whether the records commit reached the server: status fetches the records and shows the copy"),
        ("canon remote get".to_string(), "see the copy's head and when it was fetched"),
        (again, "run the command again: a repeat adds nothing twice"),
    ];
    for (command, why) in steps {
        crate::json_out::prepend_next(crate::status::NextStep {
            command,
            why: why.to_string(),
            actor: crate::status::StepActor::Agent,
            role: None,
        });
    }
}

fn scratch(copy: &Copy) -> ScratchIndex {
    let git = copy.dir.join(".git");
    ScratchIndex::new(
        git.join(format!("canon-index-{}", std::process::id())),
        git.join("objects"),
        std::ffi::OsString::new(),
    )
}

fn mode(file: &Path) -> &'static str {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if std::fs::metadata(file).is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0) {
            return "100755";
        }
    }
    let _ = file;
    "100644"
}

/// A commit on `parent` (and `others`) whose tree is `parent`'s with the work-tree files at `paths` (relative to
/// `.canon/`; a missing file removed) and the extra `entries` (`(mode, blob, path)`), with `message`. `None` when the tree
/// is `parent`'s and the commit has no other parent.
///
/// # Errors
/// `WRITE_FAILED` when git cannot write the objects.
pub fn commit_on(
    copy: &Copy,
    parent: &str,
    others: &[&str],
    paths: &[String],
    message: &str,
) -> Result<Option<String>, CliError> {
    let index = scratch(copy);
    let done = (|| -> Result<Option<String>, GitError> {
        copy.git()
            .scratch(&index)
            .args(["read-tree", parent])
            .run()?;
        let mut lines = String::new();
        let present: Vec<&String> = paths
            .iter()
            .filter(|path| copy.dir.join(path).is_file())
            .collect();
        if !present.is_empty() {
            let list: String = present.iter().map(|path| format!("{path}\n")).collect();
            let blobs = copy
                .git()
                .args(["hash-object", "-w", "--stdin-paths", "--no-filters"])
                .stdin(list.as_bytes())
                .run()?
                .stdout_trimmed();
            for (path, blob) in present.iter().zip(blobs.lines()) {
                lines.push_str(&format!("{} {blob}\t{path}\n", mode(&copy.dir.join(path))));
            }
        }
        for path in paths.iter().filter(|path| !copy.dir.join(path).is_file()) {
            lines.push_str(&format!("0 {}\t{path}\n", "0".repeat(40)));
        }
        if !lines.is_empty() {
            copy.git()
                .scratch(&index)
                .args(["update-index", "--index-info"])
                .stdin(lines.as_bytes())
                .run()?;
        }
        let tree = copy
            .git()
            .scratch(&index)
            .args(["write-tree"])
            .run()?
            .stdout_trimmed();
        if others.is_empty() && copy.tree(parent).as_deref() == Some(tree.as_str()) {
            return Ok(None);
        }
        let mut args = vec![
            "commit-tree".to_string(),
            tree,
            "-p".into(),
            parent.to_string(),
        ];
        for other in others {
            args.extend(["-p".to_string(), (*other).to_string()]);
        }
        args.extend(["-F".into(), "-".into()]);
        Ok(Some(
            copy.git()
                .args(&args)
                .stdin(message.as_bytes())
                .run()?
                .stdout_trimmed(),
        ))
    })();
    let _ = std::fs::remove_file(index.index_file());
    done.map_err(|e| {
        failed(
            "WRITE_FAILED",
            format!("cannot build the records commit: {e}"),
        )
    })
}

/// What [`land_paths`] made: the commit on the server, and the tip it was built on.
#[derive(Debug, Clone)]
pub struct Landed {
    pub commit: String,
    pub parent: String,
}

/// Build the commit of `paths` on the tip of `branch` (or on `start` when the server has no such branch yet), push it,
/// and on a refusal because another commit landed first fetch and build it again, up to [`ATTEMPTS`] times. `None` when
/// the files are what the tip holds.
///
/// # Errors
/// `REMOTE_PUSH_FAILED`, `REMOTE_PUSH_INCOMPLETE`, `REMOTE_UNAVAILABLE` for a fetch between attempts, `WRITE_FAILED`.
pub fn land_paths(
    copy: &Copy,
    branch: &str,
    start: &str,
    others: &[&str],
    paths: &[String],
    message: &str,
) -> Result<Option<Landed>, CliError> {
    let mut last = Pushed::Behind;
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            let jitter = u64::from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |time| time.subsec_nanos())
                    % 400,
            );
            std::thread::sleep(Duration::from_millis(100 + jitter));
            copy.fetch(None)
                .map_err(|failure| failure.error(copy.origin().as_deref().unwrap_or_default()))?;
        }
        let parent = copy.remote_tip(branch).unwrap_or_else(|| start.to_string());
        let Some(commit) = commit_on(copy, &parent, others, paths, message)? else {
            return Ok(None);
        };
        last = push(copy, &commit, branch);
        match last {
            Pushed::Landed => return Ok(Some(Landed { commit, parent })),
            Pushed::Behind => {}
            _ => break,
        }
    }
    Err(push_error(&last, branch))
}

/// After a push of `landed` from a copy at `base`: the branch, the index and the work tree at the commit, the drafts
/// kept, and the files another write changed in between brought in.
pub fn advance(copy: &Copy, branch: &str, base: &str, landed: &Landed, drafts: &[String]) {
    let _ = copy
        .git()
        .args([
            "update-ref",
            &format!("refs/heads/{branch}"),
            &landed.commit,
        ])
        .run();
    let _ = copy
        .git()
        .args(["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")])
        .run();
    let _ = copy.git().args(["read-tree", &landed.commit]).run();
    if landed.parent != base {
        let theirs: Vec<String> = copy
            .changed(base, &landed.parent)
            .into_iter()
            .filter(|path| !drafts.contains(path))
            .collect();
        let (present, gone): (Vec<String>, Vec<String>) = theirs
            .into_iter()
            .partition(|path| copy.files(&landed.commit).contains(path));
        if !present.is_empty() {
            let mut args = vec!["checkout-index", "-f", "--"];
            args.extend(present.iter().map(String::as_str));
            let _ = copy.git().args(args).run();
        }
        for path in gone {
            let _ = std::fs::remove_file(copy.dir.join(path));
        }
    }
}

/// The trailers of a records commit of `op` for the product at `root` on `branch`.
pub fn trailers(root: &Path, branch: &str, op: Op) -> Trailers {
    Trailers {
        product_rev: super::product_rev(root, "HEAD").unwrap_or_default(),
        product_branch: branch.to_string(),
        op,
        land: None,
        layout: LAYOUT,
    }
}

fn leaf_of(parsed: &clap::ArgMatches) -> (String, &clap::ArgMatches, Vec<&str>) {
    let mut names = Vec::new();
    let mut leaf = parsed;
    while let Some((name, sub)) = leaf.subcommand() {
        names.push(name);
        leaf = sub;
    }
    (names.join(" "), leaf, names)
}

fn flag(leaf: &clap::ArgMatches, name: &str) -> bool {
    leaf.try_get_one::<bool>(name)
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false)
}

/// The leaves that do their own remote work or read nothing of the copy.
const NO_COPY: &[&str] = &[
    "completion",
    "remote archive",
    "remote check",
    "remote disable",
    "remote enable",
    "remote exchange",
    "remote get",
    "remote land",
    "remote login",
    "remote logout",
    "remote publish",
    "remote sync",
    "init",
    "skills-install",
];

/// What a read of the records can be refused with in remote mode before it runs: the progress database's earlier name,
/// the product repository, the credential, the product tree, the copy and the server.
const READ_CODES: &[&str] = &[
    "AUTHENTICATION_REQUIRED",
    "OWNER_DENIED",
    "REMOTE_CREDENTIAL_EXPIRED",
    "REMOTE_CREDENTIAL_REQUIRED",
    "REMOTE_DENIED",
    "REMOTE_DRAFT_CONFLICT",
    "REMOTE_FORGE_UNSUPPORTED",
    "REMOTE_LAYOUT_UNSUPPORTED",
    "REMOTE_SERVER_UNSUPPORTED",
    "REMOTE_TREE_CONFLICT",
    "REMOTE_UNAVAILABLE",
    "REMOTE_WORKTREE_CONFLICT",
    "REPOSITORY_NOT_FOUND",
    "REPO_UNAVAILABLE",
    "STORAGE_FILE_CONFLICT",
    "STORAGE_MIGRATION_REQUIRED",
    "UPSTREAM_UNAVAILABLE",
];

/// What a records write adds: the product branch, the copy's own write, and the push.
const WRITE_CODES: &[&str] = &[
    "REMOTE_BRANCH_DENIED",
    "REMOTE_BRANCH_REQUIRED",
    "REMOTE_PUSH_FAILED",
    "REMOTE_PUSH_INCOMPLETE",
    "WRITE_FAILED",
];

/// The codes remote mode adds to the leaf `path` ([`begin_for_call`], the seal of a write).
pub fn codes_of(path: &str) -> Vec<&'static str> {
    if NO_COPY.contains(&path) {
        return Vec::new();
    }
    match super::class_of(path) {
        Some(Class::Unsupported) => vec!["REMOTE_OPERATION_UNSUPPORTED"],
        Some(Class::Local | Class::Product | Class::Remote) => Vec::new(),
        Some(Class::Record) => READ_CODES.iter().chain(WRITE_CODES).copied().collect(),
        None => READ_CODES.to_vec(),
    }
}

/// `main`'s start of a call in remote mode: refuse what remote mode does not do, make the copy ready for a read, the gate
/// or a records write, and open the write. Nothing for a local-mode repository. The refusal is the exit code of the
/// answer already printed.
pub fn begin_for_call(
    command_tree: &clap::Command,
    parsed: &clap::ArgMatches,
) -> Result<(), ExitCode> {
    if super::batch_child() {
        return Ok(());
    }
    let (command, leaf, names) = leaf_of(parsed);
    if NO_COPY.contains(&command.as_str())
        || !crate::run::entry::leaf_takes_repo(command_tree, &names)
    {
        return Ok(());
    }
    let repo = leaf
        .get_one::<PathBuf>("repo")
        .map_or_else(|| Path::new("."), PathBuf::as_path);
    let root = crate::context::resolve_repo_root(repo);
    let json = flag(leaf, "json");
    let label = format!("canon {command}");
    let refuse = |error: CliError| ExitCode::from(error.emit(&label, json));
    if !root.join("canon.yaml").is_file() {
        return Ok(());
    }
    // a canon.yaml that does not read is the leaf's own refusal, with the code of its subject
    let Ok(Some(settings)) = super::settings(&root) else {
        return Ok(());
    };
    let class = super::class_of(&command);
    if class == Some(Class::Unsupported) {
        // `migrate` runs its progress store step in remote mode and refuses the rest itself, `migrate-revert` refuses itself
        if command == "migrate" || command == "migrate-revert" {
            return Ok(());
        }
        return Err(refuse(refused("REMOTE_OPERATION_UNSUPPORTED", format!("`canon {command}` rewrites or deletes .canon/ as a whole, which remote mode does not do"))));
    }
    if matches!(class, Some(Class::Local | Class::Product | Class::Remote)) {
        return Ok(());
    }
    let writes = class == Some(Class::Record)
        && !flag(leaf, "dry_run")
        && crate::write_lock::holds(&command, |name| flag(leaf, name)).unwrap_or(true);
    let need = if command == "gate check" {
        Need::Gate
    } else if writes {
        Need::Write
    } else {
        Need::Read
    };
    let explicit = leaf.try_get_one::<String>("branch").ok().flatten().cloned();
    let branching = Branching {
        explicit: explicit.as_deref(),
        from_ci: flag(leaf, "from_ci"),
        tracked_canon: need == Need::Gate,
    };
    let access = Access::open(&root, settings, need, &branching)
        .map_err(|error| {
            // a read and the gate change nothing of the user's: the copy that could not be made ready is a read that failed and
            // may pass again, never the exit 1 of a gate that ran
            if need != Need::Write && error.code() == "WRITE_FAILED" {
                refused(
                    "REPO_UNAVAILABLE",
                    format!(
                        "the records copy could not be made ready for this read: {}",
                        error.message()
                    ),
                )
            } else {
                error
            }
        })
        .map_err(&refuse)?;
    if need == Need::Write {
        open(access, command, json).map_err(&refuse)?;
    }
    Ok(())
}

/// Open the write of `command` on the ready `access`.
///
/// # Errors
/// `REPO_UNAVAILABLE` when the copy's status cannot be read.
pub fn open(access: Access, command: String, json: bool) -> Result<(), CliError> {
    let drafts: Vec<String> = access
        .copy
        .drafts()?
        .into_iter()
        .map(|draft| draft.path)
        .collect();
    let before = access.copy.contents(&drafts);
    *SESSION.lock().expect("the session is not poisoned") = Some(Session {
        access,
        command,
        json,
        before,
    });
    Ok(())
}

/// Open a records write of `command` on the repository at `root` from outside the command line (the dashboard's one write,
/// a brief's approval): `false` in local mode. The caller ends it with [`seal_at`] when the write succeeded, else
/// [`abandon`].
///
/// # Errors
/// The refusals of a records write ([`Access::open`]).
pub fn open_at(root: &Path, command: &str) -> Result<bool, CliError> {
    let Ok(Some(settings)) = super::settings(root) else {
        return Ok(false);
    };
    let access = Access::open(root, settings, Need::Write, &Branching::default())?;
    open(access, command.to_string(), true)?;
    Ok(true)
}

/// [`seal`] for a write opened by [`open_at`]: its `meta.x-canon.remote`, or the error that replaces the success.
///
/// # Errors
/// The errors of [`seal`]; the written files are put back.
pub fn seal_at() -> Result<Option<Value>, CliError> {
    let sealed = seal().transpose();
    FAILED.lock().expect("the failure is not poisoned").take();
    sealed
}

/// Put back what the open write's leaf wrote: the leaf failed.
pub fn abandon() {
    if let Some(session) = SESSION.lock().expect("the session is not poisoned").take() {
        let paths = written(&session).unwrap_or_default();
        put_back(&session, &paths);
    }
}

/// Whether a write is open.
pub fn is_open() -> bool {
    SESSION
        .lock()
        .expect("the session is not poisoned")
        .is_some()
}

/// The files the leaf changed: what the status lists now and did not list before with these bytes.
fn written(session: &Session) -> Result<Vec<String>, CliError> {
    let now = session.access.copy.drafts()?;
    let paths: Vec<String> = now.into_iter().map(|draft| draft.path).collect();
    let bytes = session.access.copy.contents(&paths);
    Ok(paths
        .into_iter()
        .filter(|path| session.before.get(path) != bytes.get(path))
        .collect())
}

/// Put the files the leaf wrote back as they were before it ran.
fn put_back(session: &Session, paths: &[String]) {
    let copy = &session.access.copy;
    let mut from_index = Vec::new();
    for path in paths {
        let file = copy.dir.join(path);
        match session.before.get(path) {
            Some(Some(bytes)) => {
                let _ = std::fs::write(&file, bytes);
            }
            Some(None) => {
                let _ = std::fs::remove_file(&file);
            }
            None if copy
                .git()
                .args(["ls-files", "--error-unmatch", "--", path])
                .run()
                .is_ok() =>
            {
                from_index.push(path.as_str());
            }
            None => {
                let _ = std::fs::remove_file(&file);
            }
        }
    }
    if !from_index.is_empty() {
        let mut args = vec!["checkout-index", "-f", "--"];
        args.extend(from_index);
        let _ = copy.git().args(args).run();
    }
}

/// Commit and push what the open write's leaf changed: `None` with no write open, else `meta.x-canon.remote` or the
/// error that takes the success answer's place (the leaf's files put back).
pub fn seal() -> Option<Result<Value, CliError>> {
    let session = SESSION
        .lock()
        .expect("the session is not poisoned")
        .take()?;
    let result = seal_session(&session);
    if let Err(error) = &result {
        *FAILED.lock().expect("the failure is not poisoned") = Some(error.exit());
    }
    Some(result)
}

fn seal_session(session: &Session) -> Result<Value, CliError> {
    let access = &session.access;
    let copy = &access.copy;
    let branch = access.records_branch().to_string();
    let base = copy.head().unwrap_or_default();
    let paths = written(session)?;
    if paths.is_empty() {
        return Ok(json!({"branch": branch, "commit": base, "pushed": false}));
    }
    let message =
        trailers(&access.root, &branch, Op::Write).message(&format!("canon {}", session.command));
    match land_paths(copy, &branch, &base, &[], &paths, &message) {
        Ok(Some(landed)) => {
            let drafts: Vec<String> = session.before.keys().cloned().collect();
            advance(copy, &branch, &base, &landed, &drafts);
            Ok(json!({"branch": branch, "commit": landed.commit, "pushed": true}))
        }
        Ok(None) => {
            put_back(session, &paths);
            Ok(json!({"branch": branch, "commit": base, "pushed": false}))
        }
        Err(error) => {
            put_back(session, &paths);
            Err(error)
        }
    }
}

/// `main`'s end of a call: a write still open is sealed (a text-mode leaf prints no envelope), or put back when the leaf
/// failed; a failed seal decides the exit.
pub fn end_for_call(code: ExitCode) -> ExitCode {
    let open = SESSION.lock().expect("the session is not poisoned").take();
    if let Some(session) = open {
        if code == ExitCode::SUCCESS {
            let (json, label) = (session.json, format!("canon {}", session.command));
            *SESSION.lock().expect("the session is not poisoned") = Some(session);
            if let Some(Err(error)) = seal() {
                FAILED.lock().expect("the failure is not poisoned").take();
                return ExitCode::from(error.emit(&label, json));
            }
        } else {
            let paths = written(&session).unwrap_or_default();
            put_back(&session, &paths);
        }
    }
    FAILED
        .lock()
        .expect("the failure is not poisoned")
        .take()
        .map_or(code, ExitCode::from)
}
