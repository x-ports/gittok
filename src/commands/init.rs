use crate::cli::InitArgs;
use crate::config as config_store;
use crate::domain::config::Config;
use crate::util::paths::Paths;
use anyhow::Result;
use std::process::ExitCode;

pub fn run(args: InitArgs) -> Result<ExitCode> {
    let paths = Paths::discover()?;
    if let Some(existing) = config_store::load(&paths)? {
        println!("config already exists: {}", paths.config_file().display());
        println!("machine: {}", existing.machine);
        return Ok(ExitCode::SUCCESS);
    }
    let machine = args
        .machine
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(config_store::default_machine_name);
    let config = Config::new(machine);
    config_store::save(&paths, &config)?;
    println!("created {}", paths.config_file().display());
    println!("machine: {}", config.machine);
    println!();
    println!("next steps:");
    println!("  1. gittok token add <org> [--name <name>] [--repo <pattern>] --expires YYYY-MM-DD");
    println!("  2. gittok setup-git");
    println!("  3. gittok doctor");
    Ok(ExitCode::SUCCESS)
}
