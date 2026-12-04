//! `canon demo-init` and `canon demo-review` — the clap tree of the two operations.

use clap::{Args, Subcommand};
use std::path::PathBuf;

/// The flags of `demo-review`.
#[derive(Debug, clap::Args)]
pub struct DemoReviewArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Subcommand)]
pub enum DemoCommand {
    /// Scaffold the demo repo (gate starts RED)
    Init(DemoInitArgs),
    /// Record the missing reviewer evidence (gate turns GREEN)
    Review(DemoReviewArgs),
}

#[derive(Debug, Args)]
pub struct DemoInitArgs {
    /// Directory to set up (used as-is)
    #[arg(long, default_value = ".", value_name = "DIR")]
    pub repo: PathBuf,
    #[arg(from_global)]
    pub json: bool,
}
