use crate::domain::config::Config;
use crate::util::fs::write_private_atomic;
use crate::util::paths::Paths;
use anyhow::{Context, Result};
use std::fs;

pub fn load(paths: &Paths) -> Result<Option<Config>> {
    let path = paths.config_file();
    if !path.exists() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("reading config {}", path.display()))?;
    let config: Config =
        toml::from_str(&text).with_context(|| format!("parsing config {}", path.display()))?;
    config
        .validate()
        .with_context(|| format!("invalid config {}", path.display()))?;
    Ok(Some(config))
}

pub fn save(paths: &Paths, config: &Config) -> Result<()> {
    config
        .validate()
        .context("refusing to write invalid config")?;
    let text = toml::to_string_pretty(config).context("serializing config")?;
    write_private_atomic(&paths.config_file(), text.as_bytes())
        .with_context(|| format!("writing config {}", paths.config_file().display()))
}

pub fn load_or_default(paths: &Paths) -> Result<Config> {
    Ok(load(paths)?.unwrap_or_else(|| Config::new(default_machine_name())))
}

pub fn ensure_machine(config: &mut Config) {
    if config.machine.trim().is_empty() {
        config.machine = default_machine_name();
    }
}

pub fn default_machine_name() -> String {
    if let Ok(contents) = fs::read_to_string("/etc/hostname") {
        let name = contents.trim();
        if !name.is_empty() {
            return name.to_string();
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME") {
        let name = name.trim();
        if !name.is_empty() {
            return name.to_string();
        }
    }
    "unknown".to_string()
}
