use super::helper::{current_exe, helper_snippet};
use super::{git, git_stderr, global_helpers, global_values, run_global, scoped_helper_key};
use crate::util::fs::append_private;
use crate::util::paths::Paths;
use anyhow::{Result, bail};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct RemovedHelper {
    pub key: String,
    pub value: String,
}

impl RemovedHelper {
    pub fn label(&self) -> String {
        if self.value.is_empty() {
            format!("{} = (empty reset marker)", self.key)
        } else {
            format!("{} = {}", self.key, self.value)
        }
    }
}

pub struct SetupReport {
    pub exe: PathBuf,
    pub snippet: String,
    pub removed_helpers: Vec<RemovedHelper>,
    pub backup_path: Option<PathBuf>,
    pub hosts: Vec<String>,
}

pub fn setup(paths: &Paths, hosts: &[String]) -> Result<SetupReport> {
    let exe = current_exe()?;
    let snippet = helper_snippet(&exe);
    let mut removed: Vec<RemovedHelper> = Vec::new();

    let generic = global_helpers()?;
    for value in &generic {
        removed.push(RemovedHelper {
            key: "credential.helper".to_string(),
            value: value.clone(),
        });
    }

    let mut scoped: Vec<(String, Vec<String>)> = Vec::new();
    for host in hosts {
        let key = scoped_helper_key(host);
        let values = global_values(&key)?;
        for value in &values {
            removed.push(RemovedHelper {
                key: key.clone(),
                value: value.clone(),
            });
        }
        scoped.push((key, values));
    }

    let lost_user_config = removed
        .iter()
        .any(|entry| !entry.value.is_empty() && entry.value != snippet);
    let backup_path = if lost_user_config {
        let path = paths.config_dir().join("git-helper-backup.txt");
        let mut content = format!(
            "# gittok setup-git backup (unix time {})\n",
            time::OffsetDateTime::now_utc().unix_timestamp()
        );
        for entry in &removed {
            content.push_str(&format!("{} = {}\n", entry.key, entry.value));
        }
        append_private(&path, content.as_bytes())?;
        Some(path)
    } else {
        None
    };

    if !generic.is_empty() {
        let output = git(&["config", "--global", "--unset-all", "credential.helper"])?;
        if !output.status.success() {
            bail!(
                "could not clear existing credential.helper values: {}",
                git_stderr(&output)
            );
        }
    }
    for (key, values) in &scoped {
        if values.is_empty() {
            continue;
        }
        let output = git(&["config", "--global", "--unset-all", key])?;
        if !output.status.success() {
            bail!("could not clear {key}: {}", git_stderr(&output));
        }
    }

    run_global(&["--add", "credential.helper", ""])?;
    run_global(&["--add", "credential.helper", &snippet])?;

    for host in hosts {
        let key = format!("credential.https://{host}.useHttpPath");
        run_global(&["--replace-all", &key, "true"])?;
    }

    Ok(SetupReport {
        exe,
        snippet,
        removed_helpers: removed,
        backup_path,
        hosts: hosts.to_vec(),
    })
}
