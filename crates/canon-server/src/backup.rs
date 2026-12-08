//! `backup`: one `git bundle` of every records repository of every served owner, written to a directory as
//! `<owner>/<name>.bundle`; a repository with no commit is left out.

use std::path::Path;

use serde_json::{json, Value};

use crate::git;
use crate::service::Service;

/// Bundle every records repository into `out`: the report of the bundles written.
///
/// # Errors
/// A Forgejo call or a git run that failed.
pub fn backup(service: &Service, out: &Path) -> Result<Value, String> {
    let token = service.config.admin_token()?;
    // git runs in each mirror, so a relative `--out` is made absolute first
    let out =
        std::path::absolute(out).map_err(|e| format!("cannot resolve {}: {e}", out.display()))?;
    let mut written = Vec::new();
    for owner in &service.config.owners {
        let dir = out.join(owner);
        std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        for name in service
            .forgejo
            .org_repos(owner)
            .map_err(|e| e.to_string())?
        {
            let mirror = dir.join(format!("{name}.git"));
            let _ = std::fs::remove_dir_all(&mirror);
            let url = format!("{}/{owner}/{name}.git", service.config.forgejo_url);
            git::ok(
                &dir,
                Some(&token),
                &["clone", "-q", "--mirror", &url, &format!("{name}.git")],
            )?;
            let bundle = dir.join(format!("{name}.bundle"));
            // a repository with no commit has nothing to bundle (git refuses an empty bundle)
            if git::ok(&mirror, None, &["for-each-ref", "--count=1", "--format=x"])?.is_empty() {
                std::fs::remove_dir_all(&mirror)
                    .map_err(|e| format!("cannot remove {}: {e}", mirror.display()))?;
                continue;
            }
            let made = git::ok(
                &mirror,
                None,
                &[
                    "bundle",
                    "create",
                    "-q",
                    &bundle.display().to_string(),
                    "--all",
                ],
            );
            std::fs::remove_dir_all(&mirror)
                .map_err(|e| format!("cannot remove {}: {e}", mirror.display()))?;
            made?;
            written.push(json!({"repository": format!("{owner}/{name}"), "bundle": bundle.display().to_string()}));
        }
    }
    Ok(json!({"bundles": written}))
}
