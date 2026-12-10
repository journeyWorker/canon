//! The three checks `canon gate check` adds in remote mode (the brief's F5), fixed in the gate and not in the policy:
//!
//! - `remote_tree`: the checked-out product tree tracks no file under `.canon/`;
//! - `remote_land`: only for `--from-ci` on the product's default branch: HEAD has a land commit on the records default
//!   branch (a developer's `gate check` and the pre-commit hook do not run it);
//! - `remote_land_integrity`: the land commit the check reads (HEAD's on the default branch, else the newest whose
//!   product commit is an ancestor of HEAD) has every trailer, names an ancestor of HEAD, and has the tree its shape
//!   gives: `merge` the three-way merge of its two parents, `empty` its one parent's tree, `import` its one parent's tree
//!   with the move's `.canon/` changes.

use std::path::Path;

use canon_model::remote::{LandShape, Op, Trailers};
use canon_store::git::GitCall;

use super::copy::Copy;
use super::land::{enable_rev, import_tree, land_commit_of};
use super::sync::merge_trees;

/// One failed check: its class (`remote-tree`, …), the check's name and what was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub class: &'static str,
    pub check: &'static str,
    pub detail: String,
}

/// The newest land commit of `default`'s first-parent history whose product commit is an ancestor of `head`.
fn newest_land(copy: &Copy, root: &Path, default: &str, head: &str) -> Option<(String, Trailers)> {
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
    text.split('\x1e')
        .filter_map(|entry| entry.trim_start_matches('\n').split_once('\0'))
        .find_map(|(sha, message)| {
            let trailers = Trailers::parse(message).filter(|trailers| trailers.op == Op::Land)?;
            GitCall::new(root)
                .args(["merge-base", "--is-ancestor", &trailers.product_rev, head])
                .run()
                .is_ok()
                .then(|| (sha.to_string(), trailers))
        })
}

/// What is wrong with the land commit `commit`, `None` when its tree is what its shape gives.
fn integrity(copy: &Copy, root: &Path, default: &str, commit: &str, head: &str) -> Option<String> {
    let message = copy
        .text(&["log", "-1", "--format=%B", commit])
        .unwrap_or_default();
    let Some(trailers) = Trailers::parse(&message).filter(|trailers| trailers.op == Op::Land)
    else {
        return Some(format!(
            "land commit {commit} lacks a trailer of a land commit"
        ));
    };
    if GitCall::new(root)
        .args(["merge-base", "--is-ancestor", &trailers.product_rev, head])
        .run()
        .is_err()
    {
        return Some(format!(
            "land commit {commit} names product commit {} which is not an ancestor of HEAD",
            trailers.product_rev
        ));
    }
    let parents: Vec<String> = copy
        .text(&["log", "-1", "--format=%P", commit])
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let tree = copy.tree(commit).unwrap_or_default();
    let shape = trailers.land.unwrap_or(LandShape::Empty);
    let expected = match (shape, parents.as_slice()) {
        (LandShape::Merge, [ours, theirs]) => merge_trees(copy, None, ours, theirs)
            .ok()
            .and_then(Result::ok),
        (LandShape::Empty, [parent]) => copy.tree(parent),
        (LandShape::Import, [parent]) => enable_rev(copy, default)
            .and_then(|enabled| {
                import_tree(copy, root, &enabled, &trailers.product_rev, parent).ok()
            })
            .and_then(Result::ok),
        _ => {
            return Some(format!(
                "land commit {commit} has {} parent(s), which a `{}` land commit does not",
                parents.len(),
                shape.as_str()
            ))
        }
    };
    (expected.as_deref() != Some(tree.as_str())).then(|| {
        format!(
            "land commit {commit} (`{}`) has tree {tree}, and its shape gives {}",
            shape.as_str(),
            expected.unwrap_or_else(|| "no tree".into())
        )
    })
}

/// The failed checks of the remote-mode repository at `root`, whose copy is fetched and on `default`'s records. `ci_default`:
/// the run is `--from-ci` on the product's default branch.
pub fn failures(root: &Path, default: &str, ci_default: bool) -> Vec<Failure> {
    let mut out = Vec::new();
    if let Some(refusal) = super::tree_refusal(root) {
        out.push(Failure {
            class: "remote-tree",
            check: "remote_tree",
            detail: refusal.message().to_string(),
        });
    }
    let Some(head) = super::product_rev(root, "HEAD") else {
        return out;
    };
    let copy = Copy::new(root, None);
    let land = if ci_default {
        let found = land_commit_of(&copy, default, &head);
        if found.is_none() {
            out.push(Failure { class: "remote-land", check: "remote_land", detail: format!("HEAD {head} has no land commit on the records branch {default}: run `canon remote land --from-ci` before `canon gate check`") });
        }
        found
    } else {
        newest_land(&copy, root, default, &head)
    };
    if let Some((commit, _)) = land {
        if let Some(detail) = integrity(&copy, root, default, &commit, &head) {
            out.push(Failure {
                class: "remote-land-integrity",
                check: "remote_land_integrity",
                detail,
            });
        }
    }
    out
}
