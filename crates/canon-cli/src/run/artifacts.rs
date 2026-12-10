//! `canon artifacts` — the handlers of the group.

use crate::cli::artifacts::{
    ArtifactsCommand, ArtifactsPruneArgs, ArtifactsStoreArgs, ArtifactsVerifyArgs,
};
use std::process::ExitCode;

pub fn run(cmd: ArtifactsCommand) -> ExitCode {
    match cmd {
        ArtifactsCommand::Verify(ArtifactsVerifyArgs { repo, json }) => {
            ExitCode::from(crate::artifacts::run_verify(&repo, json))
        }
        ArtifactsCommand::Store(ArtifactsStoreArgs {
            max_artifact_mib,
            dry_run,
            repo,
            json,
            ..
        }) => ExitCode::from(crate::evidence::run_store(
            &repo,
            max_artifact_mib,
            dry_run.dry_run,
            json,
        )),
        ArtifactsCommand::Prune(ArtifactsPruneArgs {
            keep_days,
            page,
            safety,
            repo,
            json,
            ..
        }) => ExitCode::from(crate::artifacts_prune::run_prune(
            &repo,
            keep_days,
            &page.page(),
            &safety.mode(),
            json,
        )),
    }
}
