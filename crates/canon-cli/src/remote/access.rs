//! What a remote-mode command does before it reads or writes records: the refusals that need no server (the progress
//! database's earlier name, the product branch, the credential, the product tree), then the copy (made, fetched, its
//! lost files given back) put on the records branch of the product branch.
//!
//! - a **write** refuses on any fetch failure, and on a new records branch starts it at the newest land commit that is
//!   not ahead of where the product branch left the default branch;
//! - the **gate** refuses on any fetch failure;
//! - a **read** fetches for at most two seconds and otherwise answers from the copy with the warning `REMOTE_STALE`.

use std::path::{Path, PathBuf};

use canon_model::remote::{Op, Trailers};
use canon_store::git::GitCall;
use canon_store::storage::RemoteConfig;

use super::copy::{Copy, Fetch, READ_FETCH};
use super::credentials::{self, Entry};
use super::server::Server;
use super::Product;
use crate::cli_error::{refused, CliError};

/// What the command does with the records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Read,
    Gate,
    Write,
}

/// How a command names its product branch.
#[derive(Debug, Clone, Default)]
pub struct Branching<'a> {
    /// `gate check --branch`.
    pub explicit: Option<&'a str>,
    /// `--from-ci`: a detached HEAD reads `GITHUB_HEAD_REF`, then `GITHUB_REF_NAME`; a refused fetch gets a new token once.
    pub from_ci: bool,
    /// The product tree may still track `.canon/`: `remote sync --adopt` takes it out of the index, and `gate check`
    /// reports it as its `remote_tree` violation by name.
    pub tracked_canon: bool,
}

/// A copy ready for the command.
#[derive(Debug, Clone)]
pub struct Access {
    pub root: PathBuf,
    pub settings: RemoteConfig,
    pub product: Product,
    pub credential: Entry,
    pub copy: Copy,
    /// The records repository's default branch (the product's).
    pub default: String,
    /// The product branch, `None` on a detached HEAD of a read.
    pub branch: Option<String>,
}

/// The product's default branch as the product repository knows it, when it does.
pub fn product_default(root: &Path) -> Option<String> {
    GitCall::new(root)
        .args([
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ])
        .run()
        .ok()
        .and_then(|output| {
            output
                .stdout_trimmed()
                .strip_prefix("origin/")
                .map(str::to_string)
        })
}

/// The default branch the product's `origin` names (`git ls-remote --symref origin HEAD`): asked of the product's git host,
/// never the canon server, for a clone that has no `origin/HEAD`.
fn origin_default(root: &Path) -> Option<String> {
    let output = GitCall::new(root)
        .args(["ls-remote", "--symref", "origin", "HEAD"])
        .run()
        .ok()?
        .stdout_trimmed();
    output.lines().find_map(|line| {
        line.strip_prefix("ref: refs/heads/")?
            .strip_suffix("\tHEAD")
            .map(str::to_string)
    })
}

/// The git URL of the records repository, as the server names it; canon.yaml's `remote.git` (with the owner and name)
/// must give the same URL.
///
/// # Errors
/// The server's refusal, `REMOTE_UNAVAILABLE`, `CONFIG_INVALID` (`STORAGE`) for a `remote.git` the server does not name.
pub fn git_url(
    settings: &RemoteConfig,
    product: &Product,
    credential: &Entry,
) -> Result<String, CliError> {
    let server = Server::new(&settings.url, std::time::Duration::from_secs(30));
    let repository = server.repository(&product.id(), &credential.token)?;
    let url = repository["gitUrl"]
        .as_str()
        .filter(|url| !url.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            refused(
                "REMOTE_SERVER_UNSUPPORTED",
                "the canon server named no git URL for the records repository",
            )
        })?;
    // canon.yaml's `remote.git` names the same host the server does, or the credential would go where the server did not say
    if let Some(git) = &settings.git {
        let named = format!(
            "{}/{}/{}.git",
            git.trim_end_matches('/'),
            product.owner,
            product.name
        );
        if !url.eq_ignore_ascii_case(&named) {
            let fix = "remove `remote.git` from canon.yaml (canon then uses the server's URL), or set it to the host of the URL the server gives for the records repository".to_string();
            crate::json_out::prepend_next(crate::status::NextStep {
                command: "canon remote check".to_string(),
                why: format!("{fix}; then its push check passes"),
                actor: crate::status::StepActor::Human,
                role: None,
            });
            // The URLs are not repeated: a URL can carry a credential.
            return Err(refused("CONFIG_INVALID", "canon.yaml `remote.git` names another host than the canon server gives for the records repository; nothing was sent to it: the credential goes only where the server says")
                .reason("STORAGE")
                .hint(atip::Hint::text(fix)));
        }
    }
    Ok(url)
}

/// The newest commit of the records default branch's first-parent history that is a land or enable commit for a product
/// commit at or before `base` (a commit of the product repository at `root`): where a new records branch starts.
pub fn start_point(copy: &Copy, root: &Path, default: &str, base: &str) -> Option<String> {
    let log = copy
        .git()
        .args([
            "log",
            "--first-parent",
            "--format=%H%x00%B%x1e",
            &format!("refs/remotes/origin/{default}"),
        ])
        .tree_listing()
        .run()
        .ok()?;
    let text = String::from_utf8_lossy(&log.stdout).into_owned();
    for entry in text.split('\x1e') {
        let Some((sha, message)) = entry.trim_start_matches('\n').split_once('\0') else {
            continue;
        };
        let Some(trailers) = Trailers::parse(message) else {
            continue;
        };
        if !matches!(trailers.op, Op::Land | Op::Enable) {
            continue;
        }
        if GitCall::new(root)
            .args(["merge-base", "--is-ancestor", &trailers.product_rev, base])
            .run()
            .is_ok()
        {
            return Some(sha.to_string());
        }
    }
    None
}

/// Where the product branch at `root` left the default branch.
pub fn branch_base(root: &Path, default: &str) -> Option<String> {
    for target in [
        format!("refs/remotes/origin/{default}"),
        format!("refs/heads/{default}"),
    ] {
        if let Ok(output) = GitCall::new(root)
            .args(["merge-base", "HEAD", &target])
            .run()
        {
            return Some(output.stdout_trimmed());
        }
    }
    super::product_rev(root, "HEAD")
}

impl Access {
    /// Make the copy ready for `need` in the remote-mode repository at `root`.
    ///
    /// # Errors
    /// Every refusal of the brief's F3 before a command starts.
    pub fn open(
        root: &Path,
        settings: RemoteConfig,
        need: Need,
        branching: &Branching<'_>,
    ) -> Result<Access, CliError> {
        if let Some(refusal) = super::progress_db_refusal(root) {
            return Err(refusal);
        }
        let branch = match need {
            Need::Write => Some(super::product_branch(
                root,
                branching.explicit,
                branching.from_ci,
            )?),
            Need::Read | Need::Gate => {
                super::product_branch(root, branching.explicit, branching.from_ci).ok()
            }
        };
        // a write on the default branch is refused before any request to the canon server: from the product's own refs,
        // else the copy, else (a write without either) what the product's `origin` names as its HEAD
        let known_default = product_default(root)
            .or_else(|| {
                Copy::exists(root)
                    .then(|| Copy::new(root, None).default_branch())
                    .flatten()
            })
            .or_else(|| {
                (need == Need::Write)
                    .then(|| origin_default(root))
                    .flatten()
            });
        if let (Need::Write, Some(branch), Some(default)) = (need, &branch, &known_default) {
            if let Some(refusal) = super::branch_refusal(branch, default) {
                return Err(refusal);
            }
        }
        let product = super::product(root, settings.product.as_deref())?;
        let mut credential = credentials::require(&settings.url)?;
        if !branching.tracked_canon {
            if let Some(refusal) = super::tree_refusal(root) {
                return Err(refusal);
            }
        }
        let copy = if Copy::exists(root) {
            let copy = Copy::new(root, Some(&credential));
            copy.restore_deleted();
            let limit = (need == Need::Read).then_some(READ_FETCH);
            match copy.fetch(limit) {
                Ok(()) => copy,
                Err(Fetch::Unavailable(why)) if need == Need::Read => {
                    let at = copy.fetched_at().unwrap_or_else(|| "never".into());
                    crate::json_out::warn("REMOTE_STALE", format!("the records repository did not answer within two seconds ({why}); this answer reads the copy as fetched at {at}"));
                    copy
                }
                Err(Fetch::Denied(_)) if branching.from_ci => {
                    credential = super::ops::exchange_from_ci(&settings, &product)?;
                    let copy = Copy::new(root, Some(&credential));
                    copy.fetch(None)
                        .map_err(|failure| failure.error(&settings.url))?;
                    copy
                }
                Err(failure) => {
                    return Err(failure.error(copy.origin().as_deref().unwrap_or(&settings.url)))
                }
            }
        } else {
            let url = git_url(&settings, &product, &credential)?;
            Copy::make(root, &url, Some(&credential))?
        };
        let default = copy.default_branch().ok_or_else(|| refused("REMOTE_LAYOUT_UNSUPPORTED", "the records repository has no default branch: it was not made by `canon remote enable`"))?;
        if let (Need::Write, Some(branch)) = (need, &branch) {
            if let Some(refusal) = super::branch_refusal(branch, &default) {
                return Err(refusal);
            }
        }
        let access = Access {
            root: root.to_path_buf(),
            settings,
            product,
            credential,
            copy,
            default,
            branch,
        };
        access.place(need)?;
        Ok(access)
    }

    /// The records branch the command works on: the product branch's when the server has it (or a write makes it),
    /// else the default branch.
    pub fn records_branch(&self) -> &str {
        match &self.branch {
            Some(branch)
                if *branch != self.default
                    && (self.copy.remote_tip(branch).is_some()
                        || self.copy.branch().as_deref() == Some(branch.as_str())) =>
            {
                branch
            }
            _ => &self.default,
        }
    }

    /// Put the copy on the records branch: its tip on the server; for a write on a branch the server lacks, its start point.
    fn place(&self, need: Need) -> Result<(), CliError> {
        let default_tip = self.copy.remote_tip(&self.default).ok_or_else(|| {
            refused(
                "REMOTE_LAYOUT_UNSUPPORTED",
                format!("the records repository has no branch {}", self.default),
            )
        })?;
        let (branch, target) = match &self.branch {
            Some(branch) if *branch != self.default => match self.copy.remote_tip(branch) {
                Some(tip) => (branch.clone(), tip),
                None if need == Need::Write => {
                    let base = branch_base(&self.root, &self.default).unwrap_or_default();
                    (
                        branch.clone(),
                        start_point(&self.copy, &self.root, &self.default, &base)
                            .unwrap_or(default_tip),
                    )
                }
                None => (self.default.clone(), default_tip),
            },
            _ => (self.default.clone(), default_tip),
        };
        self.copy.switch(&branch, &target)
    }
}
