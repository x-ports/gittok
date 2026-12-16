use crate::cli::OrgArgs;
use crate::config as config_store;
use crate::util::paths::Paths;
use anyhow::{Result, bail};
use std::process::ExitCode;

use super::select::{resolve_token_name, scope_from_args};

pub fn run(args: OrgArgs, enabled: bool) -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let scope = scope_from_args(&args)?;
    let Some(mut config) = config_store::load(&paths)? else {
        bail!(
            "no config found at {}; add a token first",
            paths.config_file().display()
        );
    };
    let token_name = resolve_token_name(&config, &scope, args.name.as_deref())?;
    let Some(entry) = config.tokens.get_mut(&token_name) else {
        bail!("no token named '{token_name}'");
    };
    if entry.enabled == enabled {
        println!(
            "token '{token_name}' is already {}",
            if enabled { "enabled" } else { "disabled" }
        );
        return Ok(ExitCode::SUCCESS);
    }
    entry.enabled = enabled;
    config_store::save(&paths, &config)?;
    println!(
        "{} token '{token_name}' for {}/{} on machine '{}'",
        if enabled { "enabled" } else { "disabled" },
        scope.host,
        scope.org,
        config.machine
    );
    Ok(ExitCode::SUCCESS)
}
