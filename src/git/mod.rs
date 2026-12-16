pub mod helper;
pub mod setup;

use anyhow::{Context, Result, bail};
use std::process::{Command, Output};

pub(crate) fn git(args: &[&str]) -> Result<Output> {
    Command::new("git")
        .args(args)
        .output()
        .context("running git (is git installed and on PATH?)")
}

pub(crate) fn git_stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_string()
}

pub fn global_values(key: &str) -> Result<Vec<String>> {
    let output = git(&["config", "--global", "--get-all", key])?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| line.to_string())
            .collect())
    } else if output.status.code() == Some(1) {
        Ok(Vec::new())
    } else {
        bail!("git config --get-all {key} failed: {}", git_stderr(&output));
    }
}

pub fn global_helpers() -> Result<Vec<String>> {
    global_values("credential.helper")
}

pub fn get_last_global(key: &str) -> Result<Option<String>> {
    Ok(global_values(key)?.into_iter().last())
}

pub fn http_path_enabled(host: &str) -> Result<bool> {
    let scoped = format!("credential.https://{host}.useHttpPath");
    if let Some(value) = get_last_global(&scoped)? {
        return Ok(value.eq_ignore_ascii_case("true"));
    }
    if let Some(value) = get_last_global("credential.useHttpPath")? {
        return Ok(value.eq_ignore_ascii_case("true"));
    }
    Ok(false)
}

pub fn scoped_helper_key(host: &str) -> String {
    format!("credential.https://{host}.helper")
}

pub(crate) fn run_global(args: &[&str]) -> Result<()> {
    let mut full = vec!["config", "--global"];
    full.extend_from_slice(args);
    let output = git(&full)?;
    if !output.status.success() {
        bail!("git {} failed: {}", full.join(" "), git_stderr(&output));
    }
    Ok(())
}
