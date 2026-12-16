use crate::cli::OrgArgs;
use crate::config as config_store;
use crate::store;
use crate::util::paths::Paths;
use anyhow::{Context, Result, bail};
use std::process::ExitCode;

use super::select::{resolve_token_name, scope_from_args};

pub fn run(args: OrgArgs) -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let scope = scope_from_args(&args)?;
    let Some(mut config) = config_store::load(&paths)? else {
        bail!(
            "no config found at {}; nothing to remove",
            paths.config_file().display()
        );
    };
    let token_name = resolve_token_name(&config, &scope, args.name.as_deref())?;
    let Some(entry) = config.tokens.get(&token_name).cloned() else {
        bail!("no token named '{token_name}'");
    };
    store::delete_secret(&paths, entry.backend, &entry.secret_key(&token_name))
        .with_context(|| format!("deleting stored secret for token '{token_name}'"))?;
    config.tokens.remove(&token_name);
    config_store::save(&paths, &config)?;
    println!(
        "removed token '{token_name}' for {}/{} ({} secret deleted)",
        scope.host,
        scope.org,
        entry.backend.as_str()
    );
    Ok(ExitCode::SUCCESS)
}
