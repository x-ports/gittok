use crate::config as config_store;
use crate::domain::config::DEFAULT_HOST;
use crate::git::setup;
use crate::util::paths::Paths;
use anyhow::Result;
use std::process::ExitCode;

pub fn run() -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let mut hosts = match config_store::load(&paths)? {
        Some(config) => config.hosts().into_iter().collect::<Vec<_>>(),
        None => Vec::new(),
    };
    if hosts.is_empty() {
        hosts.push(DEFAULT_HOST.to_string());
    }

    let report = setup::setup(&paths, &hosts)?;
    println!("credential helper: {}", report.snippet);
    if report.removed_helpers.is_empty() {
        println!("previous global credential helpers: none");
    } else {
        println!("replaced global credential helpers:");
        for helper in &report.removed_helpers {
            println!("  - {}", helper.label());
        }
    }
    if let Some(backup) = &report.backup_path {
        println!("backup of previous helpers: {}", backup.display());
    }
    for host in &report.hosts {
        println!("credential.https://{host}.useHttpPath = true");
    }
    println!(
        "note: gittok is now the only global credential helper; unmanaged orgs get no credentials"
    );
    Ok(ExitCode::SUCCESS)
}
