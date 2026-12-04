//! `canon adapter-authorize` and `canon adapter-validate` — the clap tree of the two operations.

use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum AdapterCommand {
    /// Read and validate one provider-neutral response envelope
    Validate(AdapterValidateArgs),
    /// Authorize declared capabilities against repository policy (preflight only)
    Authorize(AdapterAuthorizeArgs),
}

#[derive(Debug, Args)]
pub struct AdapterValidateArgs {
    /// JSON response file to validate
    #[arg(long, value_name = "FILE")]
    pub response: PathBuf,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct AdapterAuthorizeArgs {
    /// JSON response file to validate and authorize
    #[arg(long, value_name = "FILE")]
    pub response: PathBuf,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
