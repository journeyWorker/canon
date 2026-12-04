//! `canon regime-show` — the clap tree of the operation.

use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum RegimeCommand {
    /// Build a canonical regime key for hook scripts
    Show(RegimeShowArgs),
}

#[derive(Debug, Args)]
pub struct RegimeShowArgs {
    /// The <role> segment (canonicalized)
    #[arg(long = "role-segment", value_name = "NAME")]
    pub role_segment: String,
    /// The <repo> segment (canonicalized)
    #[arg(long = "repo-name", value_name = "NAME")]
    pub repo_name: String,
    /// The <area> segment (canonicalized)
    #[arg(long, value_name = "NAME")]
    pub area: String,
    /// The <hash> segment (6-64-char lowercase hex; passed through, never re-hashed)
    #[arg(long, value_name = "HASH")]
    pub hash: String,
    #[arg(from_global)]
    pub json: bool,
}
