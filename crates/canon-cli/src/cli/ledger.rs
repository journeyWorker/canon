//! `canon ledger` — the clap tree of the group.

use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum LedgerCommand {
    /// Move superseded versions of every record out of the ledger into the archive
    Compact(LedgerCompactArgs),
}

#[derive(Debug, Args)]
pub struct LedgerCompactArgs {
    #[command(flatten)]
    pub safety: crate::cli::SafetyArgs,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
