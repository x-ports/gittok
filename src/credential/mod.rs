pub mod protocol;

use crate::config as config_store;
use crate::domain::config::Config;
use crate::domain::date::{parse_date, today};
use crate::domain::routing::{Selection, select};
use crate::store;
use crate::util::paths::Paths;
use anyhow::{Context, Result};
use protocol::{CredentialRequest, write_response};
use std::io::{self, Read};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Get,
    Store,
    Erase,
}

#[derive(Debug)]
pub enum Lookup {
    Provide {
        username: String,
        secret: Zeroizing<String>,
    },
    Skip {
        message: Option<String>,
    },
}

impl Lookup {
    fn skip(message: impl Into<String>) -> Self {
        Lookup::Skip {
            message: Some(message.into()),
        }
    }

    fn silent() -> Self {
        Lookup::Skip { message: None }
    }
}

pub fn lookup(
    config: &Config,
    paths: &Paths,
    request: &CredentialRequest,
    today: time::Date,
) -> Result<Lookup> {
    match request.protocol() {
        Some(protocol) if protocol == "https" => {}
        Some(protocol) => {
            return Ok(Lookup::skip(format!(
                "refusing to provide credentials for non-https protocol '{protocol}'"
            )));
        }
        None => return Ok(Lookup::silent()),
    }

    let Some(target) = request.target() else {
        return Ok(Lookup::silent());
    };

    let (token_name, entry) = match select(config, &target) {
        Selection::None => return Ok(Lookup::silent()),
        Selection::Ambiguous { names } => {
            return Ok(Lookup::skip(format!(
                "ambiguous tokens for {}: {}; make repository patterns more specific (run 'gittok doctor')",
                target.label(),
                names.join(", ")
            )));
        }
        Selection::Single { name, entry } => (name, entry),
    };

    if !entry.enabled {
        return Ok(Lookup::skip(format!(
            "token '{token_name}' for {}/{} is disabled on this machine (enable it with 'gittok allow {} --name {token_name}')",
            target.host, target.org, target.org
        )));
    }

    if let Some(expires) = &entry.expires {
        match parse_date(expires) {
            Ok(date) if date < today => {
                return Ok(Lookup::skip(format!(
                    "token '{token_name}' for {}/{} is marked expired since {expires}; rotate it with 'gittok token add {} --name {token_name} --force'",
                    target.host, target.org, target.org
                )));
            }
            Ok(_) => {}
            Err(_) => {
                return Ok(Lookup::skip(format!(
                    "token '{token_name}' for {}/{} has an invalid expiry date '{expires}'",
                    target.host, target.org
                )));
            }
        }
    }

    let key = entry.secret_key(token_name);
    let Some(secret) = store::get_secret(paths, entry.backend, &key)? else {
        return Ok(Lookup::skip(format!(
            "no stored secret for token '{token_name}' (backend: {})",
            entry.backend.as_str()
        )));
    };

    Ok(Lookup::Provide {
        username: entry.username.clone(),
        secret,
    })
}

pub fn run_helper(paths: &Paths, action: Action) -> Result<()> {
    let mut input = Zeroizing::new(String::new());
    io::stdin()
        .read_to_string(&mut input)
        .context("reading git credential request from stdin")?;

    match action {
        Action::Store | Action::Erase => Ok(()),
        Action::Get => {
            let request = protocol::parse_request(&input);
            let Some(config) = config_store::load(paths)? else {
                return Ok(());
            };
            match lookup(&config, paths, &request, today())? {
                Lookup::Provide { username, secret } => write_response(&username, &secret),
                Lookup::Skip { message } => {
                    if let Some(message) = message {
                        eprintln!("gittok: {message}");
                    }
                    Ok(())
                }
            }
        }
    }
}
