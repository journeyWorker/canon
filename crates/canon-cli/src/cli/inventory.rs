//! `canon inventory` — the clap tree of the group.

use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum InventoryCommand {
    /// Validate each spec root, then materialize scenario index records
    Sync(InventorySyncArgs),
}

#[derive(Debug, Args)]
pub struct InventorySyncArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// Sync exactly one ad hoc root, overriding canon.yaml's specs.roots[]
    #[arg(long, value_name = "DIR")]
    pub spec_root: Option<PathBuf>,
    #[command(flatten)]
    pub dry_run: crate::cli::DryRunArgs,
    #[arg(from_global)]
    pub json: bool,
}
