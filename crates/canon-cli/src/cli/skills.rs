//! `canon skills` — the clap tree of the group.

use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum SkillsCommand {
    /// Install the canonical `canon` bundle or legacy developer skills.
    Install(SkillsInstallArgs),
    /// Check canonical projections without writing; exit 1 on drift, a legacy remnant, or a lock another canon version wrote.
    Check(SkillsCheckArgs),
    /// Print diagnostics for canonical projections, the install lock's canon version, legacy remnants, canon projections for a harness that is not selected, and other skills whose description claims build work; reports only, never edits.
    Doctor(SkillsDoctorArgs),
}

#[derive(Debug, Args)]
pub struct SkillsInstallArgs {
    /// Developer override: read SKILL.src.md's frontmatter and scripts/ from this directory instead of the text built into the binary; defaults to CANON_SKILLS_SOURCE, else the built-in text.
    #[arg(long, value_name = "DIR")]
    pub skills_source: Option<PathBuf>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// A harness to project (repeatable, once per name): `claude`, `codex`, `omp` or `pi`;
    /// also rewrites `skills.providers` in the target's canon.yaml. Omitted, and no `--no-harness`: canon.yaml
    /// `skills.providers`, else the install lock's providers, else the detected `.claude`,
    /// `.codex`, `.omp`, `.pi` directories; none detected installs nothing. Codex is
    /// projected to `.agents/skills/canon/`.
    #[arg(long, value_name = "NAME", value_parser = clap::builder::PossibleValuesParser::new(crate::skills::harness_option_names()))]
    pub harness: Vec<String>,
    /// Project no harness: records an empty `skills.providers` in the target's canon.yaml and installs nothing
    #[arg(long)]
    pub no_harness: bool,
    #[command(flatten)]
    pub dry_run: crate::cli::DryRunArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SkillsCheckArgs {
    /// Source directory; defaults to CANON_SKILLS_SOURCE or canon/skills.
    #[arg(long, value_name = "DIR")]
    pub skills_source: Option<PathBuf>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// A harness to inspect (repeatable, once per name): `claude`, `codex`, `omp` or `pi`. Omitted, and no `--no-harness`: as for install.
    #[arg(long, value_name = "NAME", value_parser = clap::builder::PossibleValuesParser::new(crate::skills::harness_option_names()))]
    pub harness: Vec<String>,
    /// Inspect no harness: the selection is an empty list
    #[arg(long)]
    pub no_harness: bool,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SkillsDoctorArgs {
    /// Source directory; defaults to CANON_SKILLS_SOURCE or canon/skills.
    #[arg(long, value_name = "DIR")]
    pub skills_source: Option<PathBuf>,
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// A harness to inspect (repeatable, once per name): `claude`, `codex`, `omp` or `pi`. Omitted, and no `--no-harness`: as for install.
    #[arg(long, value_name = "NAME", value_parser = clap::builder::PossibleValuesParser::new(crate::skills::harness_option_names()))]
    pub harness: Vec<String>,
    /// Inspect no harness: the selection is an empty list
    #[arg(long)]
    pub no_harness: bool,
    #[arg(from_global)]
    pub json: bool,
}

