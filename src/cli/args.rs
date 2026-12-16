use crate::credential::Action;
use crate::domain::config::DEFAULT_HOST;
use crate::domain::token::DEFAULT_USERNAME;
use crate::store::BackendChoice;
use clap::{Args, Subcommand, ValueEnum};

#[derive(Args, Debug)]
pub struct InitArgs {
    /// Machine label stored in the config (defaults to the hostname)
    #[arg(long)]
    pub machine: Option<String>,
}

#[derive(Args, Debug)]
pub struct OrgArgs {
    /// Organization (or user) that owns the repositories
    pub org: String,
    /// GitHub host (use your GHES hostname if applicable)
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,
    /// Token name; required when the organization has multiple tokens
    #[arg(long)]
    pub name: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum TokenCommands {
    /// Store or rotate a token for an organization (optionally scoped to repositories)
    Add(TokenAddArgs),
    /// List configured tokens (never prints secrets)
    List(TokenListArgs),
    /// Remove a token and its stored secret
    Remove(OrgArgs),
}

#[derive(Args, Debug)]
pub struct TokenAddArgs {
    /// Organization (or user) that owns the repositories
    pub org: String,
    /// GitHub host (use your GHES hostname if applicable)
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,
    /// Token name (defaults to the organization name); names are unique per machine
    #[arg(long)]
    pub name: Option<String>,
    /// Username sent to git (installation tokens use x-access-token)
    #[arg(long, default_value = DEFAULT_USERNAME)]
    pub username: String,
    /// Repository pattern within the organization (repeatable, supports '*'); omit for all repos
    #[arg(long = "repo", value_name = "PATTERN")]
    pub repos: Vec<String>,
    /// Token expiry as YYYY-MM-DD; gittok refuses to use it after this date
    #[arg(long, value_name = "YYYY-MM-DD")]
    pub expires: Option<String>,
    /// Free-form note shown by 'gittok token list'
    #[arg(long)]
    pub note: Option<String>,
    /// Where to store the secret (auto prefers the OS keyring)
    #[arg(long, value_enum, default_value_t = BackendArg::Auto)]
    pub backend: BackendArg,
    /// Overwrite and rotate an existing token with the same name
    #[arg(long)]
    pub force: bool,
    /// Read the token from stdin even when stdin is a terminal
    #[arg(long)]
    pub token_stdin: bool,
}

#[derive(Args, Debug)]
pub struct TokenListArgs {
    /// Output machine-readable JSON (metadata only, never secrets)
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct CredentialArgs {
    #[arg(value_enum)]
    pub action: CredentialActionArg,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum BackendArg {
    Auto,
    Keyring,
    File,
}

impl From<BackendArg> for BackendChoice {
    fn from(value: BackendArg) -> Self {
        match value {
            BackendArg::Auto => BackendChoice::Auto,
            BackendArg::Keyring => BackendChoice::Keyring,
            BackendArg::File => BackendChoice::File,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CredentialActionArg {
    Get,
    Store,
    Erase,
}

impl From<CredentialActionArg> for Action {
    fn from(value: CredentialActionArg) -> Self {
        match value {
            CredentialActionArg::Get => Action::Get,
            CredentialActionArg::Store => Action::Store,
            CredentialActionArg::Erase => Action::Erase,
        }
    }
}
