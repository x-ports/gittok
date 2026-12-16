use crate::domain::date::parse_date;
use crate::domain::naming::{
    validate_host, validate_org, validate_repo_pattern, validate_username,
};
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

pub const DEFAULT_USERNAME: &str = "x-access-token";

fn default_username() -> String {
    DEFAULT_USERNAME.to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Keyring,
    File,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Keyring => "keyring",
            Backend::File => "file",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenEntry {
    pub host: String,
    pub org: String,
    #[serde(default = "default_username")]
    pub username: String,
    pub backend: Backend,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl TokenEntry {
    pub fn secret_key(&self, name: &str) -> String {
        format!("{}/{}/{}", self.host, self.org, name)
    }

    pub fn has_catch_all(&self) -> bool {
        self.repos.is_empty() || self.repos.iter().any(|pattern| pattern == "*")
    }

    pub fn validate(&self) -> Result<()> {
        validate_host(&self.host)?;
        validate_org(&self.org)?;
        validate_username(&self.username)?;
        for pattern in &self.repos {
            validate_repo_pattern(pattern)?;
        }
        if let Some(expires) = &self.expires {
            parse_date(expires)?;
        }
        if let Some(note) = &self.note
            && note.chars().any(|c| c.is_control())
        {
            bail!("note contains control characters");
        }
        Ok(())
    }
}
