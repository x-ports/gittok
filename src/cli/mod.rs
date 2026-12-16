pub mod args;

pub use args::{
    BackendArg, CredentialActionArg, CredentialArgs, InitArgs, OrgArgs, TokenAddArgs,
    TokenCommands, TokenListArgs,
};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "gittok",
    version,
    about = "Per-organization and per-repository Git credentials via a fail-closed git credential helper",
    long_about = "gittok keeps one or more named GitHub tokens per organization on each machine and routes git credential requests to the most specific matching token. Tokens not configured for this machine, disabled, expired or ambiguous get no credentials."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create the per-machine config file
    Init(InitArgs),
    /// Add, list or remove named tokens
    Token {
        #[command(subcommand)]
        command: TokenCommands,
    },
    /// Enable a token on this machine (use --name when the org has several)
    Allow(OrgArgs),
    /// Disable a token on this machine without deleting its secret
    Deny(OrgArgs),
    /// Install gittok as the global git credential helper (fail-closed)
    SetupGit,
    /// Check config, token stores, routing conflicts and git integration
    Doctor,
    /// Git credential helper protocol entrypoint (get/store/erase)
    GitCredential(CredentialArgs),
}
