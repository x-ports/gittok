mod git_checks;
mod tokens;

use super::report::Reporter;
use crate::config as config_store;
use crate::domain::date::today;
use crate::domain::routing::find_conflicts;
use crate::util::paths::Paths;
use anyhow::Result;
use std::process::ExitCode;

pub fn run() -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let mut report = Reporter::new();
    println!("gittok doctor");
    println!("config: {}", paths.config_file().display());

    let config = match config_store::load(&paths) {
        Ok(Some(config)) => config,
        Ok(None) => {
            report.fail(format!(
                "config not found at {} (run 'gittok init')",
                paths.config_file().display()
            ));
            return finish(&report);
        }
        Err(err) => {
            report.fail(format!("config error: {err:#}"));
            return finish(&report);
        }
    };
    report.ok(format!("machine: {}", config.machine));

    let today = today();
    if config.tokens.is_empty() {
        report.warn("no tokens configured for this machine");
    }
    for (name, entry) in &config.tokens {
        tokens::check_token(&mut report, &paths, name, entry, today);
    }
    for conflict in find_conflicts(&config) {
        report.fail(format!(
            "token conflict for {}/{}: '{}' and '{}' {}; make repository patterns more specific",
            conflict.host, conflict.org, conflict.first, conflict.second, conflict.reason
        ));
    }
    git_checks::check_git(&mut report, &config);
    finish(&report)
}

fn finish(report: &Reporter) -> Result<ExitCode> {
    if report.failures() > 0 {
        println!(
            "doctor: {} failure(s), {} warning(s)",
            report.failures(),
            report.warnings()
        );
        Ok(ExitCode::FAILURE)
    } else {
        println!("doctor: ok ({} warning(s))", report.warnings());
        Ok(ExitCode::SUCCESS)
    }
}
