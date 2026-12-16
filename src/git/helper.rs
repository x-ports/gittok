use super::global_helpers;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub fn helper_snippet(exe: &Path) -> String {
    format!("!{} git-credential", shell_quote(&exe.to_string_lossy()))
}

pub fn current_exe() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("locating the gittok executable")?;
    Ok(exe.canonicalize().unwrap_or(exe))
}

pub fn current_snippet() -> Result<String> {
    Ok(helper_snippet(&current_exe()?))
}

pub struct HelperStatus {
    pub helpers: Vec<String>,
    pub ours_index: Option<usize>,
    pub reset_before: bool,
}

pub fn helper_status(snippet: &str) -> Result<HelperStatus> {
    let helpers = global_helpers()?;
    let ours_index = helpers.iter().position(|helper| helper == snippet);
    let reset_before = ours_index
        .map(|index| helpers[..index].iter().any(|helper| helper.is_empty()))
        .unwrap_or(false);
    Ok(HelperStatus {
        helpers,
        ours_index,
        reset_before,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_shell_paths_and_builds_snippet() {
        assert_eq!(shell_quote("/odd path/it's"), "'/odd path/it'\\''s'");
        assert_eq!(
            helper_snippet(Path::new("/home/x/.local/bin/gittok")),
            "!'/home/x/.local/bin/gittok' git-credential"
        );
    }
}
