//! `canon remote` — the clap tree of the group (0.51, remote mode).

use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum RemoteCommand {
    /// Show the storage mode, the server, the copy of the records and the credential; sends nothing
    Get(RemoteGetArgs),
    /// Check the server, the layout and surface versions, the records repository, the push and the protection rules
    Check(RemoteCheckArgs),
    /// Keep a Forgejo token for a canon server, read from stdin
    Login(RemoteLoginArgs),
    /// Forget the credential kept for a canon server
    Logout(RemoteLogoutArgs),
    /// Exchange this CI job's identity token for a token narrowed to the records repository
    Exchange(RemoteExchangeArgs),
    /// Make or update the records branch of the product branch, and put the copy on it
    Sync(RemoteSyncArgs),
    /// Send the drafts of the copy (files changed by hand) as one records commit
    Publish(RemotePublishArgs),
    /// Write the land commit of a product commit of the default branch to the records default branch
    Land(RemoteLandArgs),
    /// Move the records to a canon server: the records repository and a branch that leaves .canon/ out of the product
    Enable(RemoteEnableArgs),
    /// Move the records back into the product repository: a branch that tracks .canon/ again
    Disable(RemoteDisableArgs),
    /// Make the records repository read-only once the product's default branch is in local mode again
    Archive(RemoteArchiveArgs),
}

#[derive(Debug, Args)]
pub struct RemoteGetArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteCheckArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteLoginArgs {
    /// The canon server, as canon.yaml's `remote.url` names it
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    /// Read the Forgejo token from stdin
    #[arg(long)]
    pub token_stdin: bool,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteLogoutArgs {
    /// The canon server whose credential to forget
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteExchangeArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// Read this GitHub Actions job's identity token (the job needs `permissions: id-token: write`)
    #[arg(long)]
    pub from_ci: bool,
    /// The canon server (default: canon.yaml's `remote.url`)
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteSyncArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// The product branch (default: the branch HEAD is on)
    #[arg(long, value_name = "BRANCH")]
    pub branch: Option<String>,
    /// The last commit of a branch that was open when the repository moved to remote mode: its .canon/ becomes the records branch
    #[arg(long, value_name = "COMMIT")]
    pub adopt: Option<String>,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemotePublishArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteLandArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// In a GitHub Actions job: get the token with its identity, and read the merged branch from the commit's pull request
    #[arg(long)]
    pub from_ci: bool,
    /// The records branch to merge (default: the head branch of the commit's pull request, with --from-ci)
    #[arg(long, value_name = "BRANCH")]
    pub branch: Option<String>,
    /// The product commit of the default branch to land (default: HEAD)
    #[arg(long, value_name = "COMMIT")]
    pub product_rev: Option<String>,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteEnableArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// The canon server to move the records to
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    #[command(flatten)]
    pub safety: crate::cli::SafetyArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteDisableArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    #[command(flatten)]
    pub safety: crate::cli::SafetyArgs,
    #[arg(from_global)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct RemoteArchiveArgs {
    #[command(flatten)]
    pub repo: crate::cli::RepoArgs,
    /// The canon server that holds the records repository
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    /// The product repository as `github.com/<owner>/<name>` (default: read from `origin`)
    #[arg(long, value_name = "REPOSITORY")]
    pub product: Option<String>,
    #[command(flatten)]
    pub safety: crate::cli::SafetyArgs,
    #[arg(from_global)]
    pub json: bool,
}
