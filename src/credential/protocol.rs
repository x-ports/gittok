use crate::domain::routing::{Target, target_from_host_path};
use anyhow::{Context, Result};
use std::io::Write;
use zeroize::Zeroizing;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CredentialRequest {
    pub protocol: Option<String>,
    pub host: Option<String>,
    pub path: Option<String>,
    pub url: Option<String>,
}

pub fn parse_request(input: &str) -> CredentialRequest {
    let mut request = CredentialRequest::default();
    for line in input.lines() {
        if line.is_empty() {
            break;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "protocol" => request.protocol = Some(value.to_string()),
            "host" => request.host = Some(value.to_string()),
            "path" => request.path = Some(value.to_string()),
            "url" => request.url = Some(value.to_string()),
            _ => {}
        }
    }
    request
}

impl CredentialRequest {
    pub fn protocol(&self) -> Option<String> {
        if let Some(protocol) = &self.protocol {
            return Some(protocol.to_ascii_lowercase());
        }
        let raw = self.url.as_deref()?;
        Some(url::Url::parse(raw).ok()?.scheme().to_ascii_lowercase())
    }

    pub fn target(&self) -> Option<Target> {
        let (url_host, url_path) = match self.url.as_deref() {
            Some(raw) => {
                let parsed = url::Url::parse(raw).ok()?;
                let host = match parsed.port() {
                    Some(port) => format!("{}:{port}", parsed.host_str()?),
                    None => parsed.host_str()?.to_string(),
                };
                (Some(host), Some(parsed.path().to_string()))
            }
            None => (None, None),
        };
        let host = self.host.clone().or(url_host)?;
        let path = self.path.clone().or(url_path).unwrap_or_default();
        target_from_host_path(&host, &path)
    }
}

pub fn write_response(username: &str, secret: &Zeroizing<String>) -> Result<()> {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "username={username}").context("writing username")?;
    writeln!(stdout, "password={}", secret.as_str()).context("writing password")?;
    stdout.flush().context("flushing credentials")?;
    Ok(())
}
