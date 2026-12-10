//! `canon features` — the clap tree of the group.

use crate::scaffold::AreaSurface;
use canon_model::ProjectId;
use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum FeatureCommand {
    /// Create a fresh .feature file for a new area.surface
    #[command(name = "create")]
    New(FeatureNewArgs),
}

#[derive(Debug, Args)]
pub struct FeatureNewArgs {
    /// <area>.<surface> the fresh .feature file scaffolds
    #[arg(long = "id", id = "id", value_name = "ID", value_parser = crate::scaffold::parse_area_surface)]
    pub surface: AreaSurface,
    /// The Feature: header label
    #[arg(long, value_name = "TEXT")]
    pub title: String,
    /// Agent id written into provenance (env: CANON_ACTOR)
    #[arg(long = "actor", env = "CANON_ACTOR", default_value = "canon-scaffold", value_name = "ACTOR_ID", value_parser = crate::cli::trimmed)]
    pub actor_id: String,
    #[command(flatten)]
    pub session: crate::cli::SessionArgs,
    /// Which configured `specs.roots[]` entry to write under, by its id. Required only when the repo configures more than one
    #[arg(long = "project", value_parser = crate::review::parse_project_id, value_name = "PROJECT_ID")]
    pub project_id: Option<ProjectId>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}
