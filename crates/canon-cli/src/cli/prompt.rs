//! `canon prompts` — the clap tree of the group.

use clap::{Args, Subcommand};
use std::path::PathBuf;

/// The flags of `prompts create`.
#[derive(Debug, clap::Args)]
pub struct PromptAddArgs {
    /// The bundle to register, `NAME@VERSION`
    #[arg(long = "id", id = "id", value_name = "ID", value_parser = crate::dispatch::parse_prompt_bundle)]
    pub bundle: crate::context_pack::PromptBundleSelection,
    /// Repository-relative input manifest
    #[arg(long, value_name = "FILE")]
    pub manifest: PathBuf,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Subcommand)]
pub enum PromptCommand {
    /// Add a prompt bundle from a repository-local JSON manifest
    #[command(name = "create")]
    Add(PromptAddArgs),
    /// Select a registered prompt bundle version
    #[command(name = "get")]
    Show(PromptShowArgs),
}

#[derive(Debug, Args)]
pub struct PromptShowArgs {
    /// The bundle to show, `NAME@VERSION`
    #[arg(id = "id", value_name = "ID", value_parser = crate::dispatch::parse_prompt_bundle)]
    pub bundle: crate::context_pack::PromptBundleSelection,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
