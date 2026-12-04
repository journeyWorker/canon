//! `canon tasks` — the clap tree of the group.

use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    /// Flip one task checkbox, gated on real evidence (fails closed)
    Done(TaskDoneArgs),
}

#[derive(Debug, Args)]
pub struct TaskDoneArgs {
    /// The task's number in its change's plan (`<n>` of `<change>#<n>`)
    #[arg(id = "id", value_name = "ID", value_parser = crate::gate::parse_task_number)]
    pub number: String,
    /// The change whose plan holds the task
    #[arg(long, value_name = "ID", value_parser = crate::subject::parse_change_id)]
    pub parent: canon_model::ChangeId,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
