mod doctor;
mod init;
mod report;
mod select;
mod setup_git;
mod toggle;
mod token_add;
mod token_list;
mod token_remove;

use crate::cli::{Cli, Commands, TokenCommands};
use crate::credential;
use crate::util::paths::Paths;
use anyhow::Result;
use std::process::ExitCode;

pub fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Commands::Init(args) => init::run(args),
        Commands::Token { command } => match command {
            TokenCommands::Add(args) => token_add::run(args),
            TokenCommands::List(args) => token_list::run(args),
            TokenCommands::Remove(args) => token_remove::run(args),
        },
        Commands::Allow(args) => toggle::run(args, true),
        Commands::Deny(args) => toggle::run(args, false),
        Commands::SetupGit => setup_git::run(),
        Commands::Doctor => doctor::run(),
        Commands::GitCredential(args) => {
            credential::run_helper(&Paths::discover()?, args.action.into())?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
