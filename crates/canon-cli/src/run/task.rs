//! `canon tasks` — the handlers of the group.

use crate::cli::task::{TaskCommand, TaskDoneArgs};
use std::process::ExitCode;

pub fn run(cmd: TaskCommand) -> ExitCode {
    match cmd {
        TaskCommand::Done(TaskDoneArgs {
            number,
            parent,
            repo,
            json,
            ..
        }) => ExitCode::from(crate::gate::run_task(
            &repo,
            &format!("{parent}#{number}"),
            json,
        )),
    }
}
