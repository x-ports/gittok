use crate::commands::report::Reporter;
use crate::domain::config::Config;
use crate::git;
use crate::git::helper;

pub fn check_git(report: &mut Reporter, config: &Config) {
    match helper::current_snippet() {
        Ok(snippet) => match helper::helper_status(&snippet) {
            Ok(status) => check_helper_status(report, &snippet, &status),
            Err(err) => report.fail(format!("could not inspect git config: {err:#}")),
        },
        Err(err) => report.fail(format!("could not locate gittok executable: {err:#}")),
    }

    for host in config.hosts() {
        match git::http_path_enabled(&host) {
            Ok(true) => report.ok(format!("credential.https://{host}.useHttpPath = true")),
            Ok(false) => report.fail(format!(
                "credential.https://{host}.useHttpPath is not true; run 'gittok setup-git'"
            )),
            Err(err) => report.fail(format!("could not check git config for {host}: {err:#}")),
        }
        let scoped_key = git::scoped_helper_key(&host);
        match git::global_values(&scoped_key) {
            Ok(values) if values.is_empty() => {}
            Ok(_) => report.fail(format!(
                "URL-scoped credential helpers for {host} remain configured and can bypass gittok; run 'gittok setup-git'"
            )),
            Err(err) => report.fail(format!("could not check {scoped_key}: {err:#}")),
        }
    }
}

fn check_helper_status(report: &mut Reporter, snippet: &str, status: &helper::HelperStatus) {
    let Some(index) = status.ours_index else {
        report.fail(format!(
            "git credential helper for this executable is not configured; run 'gittok setup-git' (expected '{snippet}')"
        ));
        return;
    };
    if status.reset_before {
        report.ok("git credential helper configured (gittok, fail-closed)");
    } else {
        report.warn(
            "git credential helper configured but earlier helpers may still supply credentials; run 'gittok setup-git'",
        );
    }
    let after: Vec<&str> = status
        .helpers
        .iter()
        .skip(index + 1)
        .filter(|helper| !helper.is_empty())
        .map(String::as_str)
        .collect();
    if !after.is_empty() {
        report.fail(format!(
            "other credential helpers are configured after gittok and can bypass fail-closed routing: {}; run 'gittok setup-git'",
            after.join(", ")
        ));
    }
}
