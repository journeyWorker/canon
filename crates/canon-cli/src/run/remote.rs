//! `canon remote` — the handlers of the group.

use std::process::ExitCode;

use crate::cli::remote::RemoteCommand;
use crate::cli_error::{refused, CliError, CliErrorExt as _};
use crate::context::resolve_repo_root;
use crate::json_out::Report;

fn answer<R: Report>(
    command: &str,
    json: bool,
    result: Result<R, CliError>,
    line: impl FnOnce(&R) -> String,
) -> ExitCode {
    match result {
        Ok(report) => {
            if json {
                crate::json_out::data(command, &report);
            } else {
                println!("{}", line(&report));
            }
            ExitCode::SUCCESS
        }
        Err(error) => ExitCode::from(error.emit(&format!("canon {command}"), json)),
    }
}

/// A destructive leaf's answer: a preview printed itself (`None`), a commit's report is printed here.
fn committed<R: Report>(
    command: &str,
    json: bool,
    result: Result<Option<R>, CliError>,
    line: impl FnOnce(&R) -> String,
) -> ExitCode {
    match result {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(report)) => answer(command, json, Ok(report), line),
        Err(error) => ExitCode::from(error.emit(&format!("canon {command}"), json)),
    }
}

pub fn run(cmd: RemoteCommand) -> ExitCode {
    match cmd {
        RemoteCommand::Get(args) => answer(
            "remote get",
            args.json,
            crate::remote::ops::get(&resolve_repo_root(&args.repo)),
            |report| {
                let copy = report.copy.as_ref().map_or_else(
                    || "no copy yet".to_string(),
                    |copy| {
                        format!(
                            "copy at {} ({} behind, {})",
                            copy.head.as_deref().unwrap_or("-"),
                            copy.behind,
                            if copy.dirty { "drafts" } else { "clean" }
                        )
                    },
                );
                match &report.url {
                Some(url) => format!("canon remote: remote mode, server {url}, records branch {}, {copy}, credential {}", report.records_branch.as_deref().unwrap_or("-"), report.credential.unwrap_or("none")),
                None => "canon remote: local mode".to_string(),
            }
            },
        ),
        RemoteCommand::Check(args) => answer(
            "remote check",
            args.json,
            crate::remote::ops::check_remote(&resolve_repo_root(&args.repo)),
            |report| {
                report
                    .checks
                    .iter()
                    .map(|check| {
                        format!(
                            "{} {}: {}",
                            if check.ok { "ok  " } else { "FAIL" },
                            check.name,
                            check.detail
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            },
        ),
        RemoteCommand::Login(args) => {
            if !args.token_stdin {
                return ExitCode::from(
                    refused(
                        "INPUT_INVALID",
                        "`remote login` reads the token from stdin only: pass --token-stdin",
                    )
                    .reason("MISSING_ARGUMENT")
                    .field("/tokenStdin")
                    .emit("canon remote login", args.json),
                );
            }
            answer(
                "remote login",
                args.json,
                crate::remote::ops::login(&args.url.unwrap_or_default()),
                |report| format!("canon remote login: kept a token for {}", report.url),
            )
        }
        RemoteCommand::Logout(args) => answer(
            "remote logout",
            args.json,
            crate::remote::ops::logout(&args.url.unwrap_or_default()),
            |report| {
                if report.removed {
                    format!(
                        "canon remote logout: forgot the credential for {}",
                        report.id
                    )
                } else {
                    format!(
                        "canon remote logout: no credential was kept for {}",
                        report.id
                    )
                }
            },
        ),
        RemoteCommand::Exchange(args) => {
            if !args.from_ci {
                return ExitCode::from(refused("INPUT_INVALID", "`remote exchange` exchanges a CI identity token: pass --from-ci in a GitHub Actions job").reason("MISSING_ARGUMENT").field("/fromCi").emit("canon remote exchange", args.json));
            }
            answer(
                "remote exchange",
                args.json,
                crate::remote::ops::exchange(&resolve_repo_root(&args.repo), args.url.as_deref()),
                |report| {
                    format!(
                        "canon remote exchange: a token of {} for {}, until {}",
                        report.account, report.repository, report.expires_at
                    )
                },
            )
        }
        RemoteCommand::Sync(args) => answer(
            "remote sync",
            args.json,
            crate::remote::sync::sync(
                &resolve_repo_root(&args.repo),
                args.branch.as_deref(),
                args.adopt.as_deref(),
            ),
            |report| {
                format!(
                    "canon remote sync: records branch {} at {}{}{}",
                    report.id,
                    report.head,
                    if report.created { ", made" } else { "" },
                    if report.merged.is_empty() {
                        String::new()
                    } else {
                        format!(", {} land commit(s) merged", report.merged.len())
                    }
                )
            },
        ),
        RemoteCommand::Publish(args) => answer(
            "remote publish",
            args.json,
            crate::remote::sync::publish(&resolve_repo_root(&args.repo)),
            |report| {
                if report.pushed {
                    format!(
                        "canon remote publish: {} draft(s) sent as {}",
                        report.files.len(),
                        report.id
                    )
                } else {
                    "canon remote publish: no draft to send".to_string()
                }
            },
        ),
        RemoteCommand::Land(args) => answer(
            "remote land",
            args.json,
            crate::remote::land::land(
                &resolve_repo_root(&args.repo),
                args.from_ci,
                args.branch.as_deref(),
                args.product_rev.as_deref(),
            ),
            |report| {
                format!(
                    "canon remote land: {} land commit {} for {} ({})",
                    report.shape, report.land_commit, report.id, report.status
                )
            },
        ),
        RemoteCommand::Enable(args) => {
            let result = crate::remote::enable::enable(
                &resolve_repo_root(&args.repo),
                &args.url.unwrap_or_default(),
                &args.safety,
                args.json,
            );
            committed("remote enable", args.json, result, |report| {
                format!("canon remote enable: the records are on {}; push {} and open its pull request (commit {})", report.url, report.branch, report.commit.as_deref().unwrap_or("-"))
            })
        }
        RemoteCommand::Disable(args) => {
            let result = crate::remote::enable::disable(
                &resolve_repo_root(&args.repo),
                &args.safety,
                args.json,
            );
            committed("remote disable", args.json, result, |report| {
                format!("canon remote disable: {} file(s) are back under .canon/ on {}; push it and open its pull request", report.files, report.branch)
            })
        }
        RemoteCommand::Archive(args) => {
            let result = crate::remote::enable::archive(
                &resolve_repo_root(&args.repo),
                &args.url.unwrap_or_default(),
                args.product.as_deref(),
                &args.safety,
                args.json,
            );
            committed("remote archive", args.json, result, |report| {
                format!("canon remote archive: {} is read-only", report.id)
            })
        }
    }
}
