use crate::domain::naming::validate_token_name;
use crate::domain::token::TokenEntry;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CONFIG_VERSION: u32 = 2;
pub const DEFAULT_HOST: &str = "github.com";

fn default_version() -> u32 {
    CONFIG_VERSION
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub machine: String,
    #[serde(default)]
    pub tokens: BTreeMap<String, TokenEntry>,
}

impl Config {
    pub fn new(machine: impl Into<String>) -> Self {
        Self {
            version: CONFIG_VERSION,
            machine: machine.into(),
            tokens: BTreeMap::new(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.version != CONFIG_VERSION {
            bail!(
                "unsupported config version {} (expected {})",
                self.version,
                CONFIG_VERSION
            );
        }
        if self.machine.trim().is_empty() {
            bail!("machine name is empty in config");
        }
        for (name, entry) in &self.tokens {
            validate_token_name(name)
                .map_err(|err| anyhow::anyhow!("token name '{name}': {err}"))?;
            entry
                .validate()
                .map_err(|err| anyhow::anyhow!("token '{name}': {err}"))?;
        }
        Ok(())
    }

    pub fn hosts(&self) -> BTreeSet<String> {
        self.tokens
            .values()
            .map(|entry| entry.host.clone())
            .collect()
    }
}
