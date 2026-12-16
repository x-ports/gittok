use crate::cli::TokenListArgs;
use crate::config as config_store;
use crate::domain::config::Config;
use crate::domain::date::{parse_date, today};
use crate::util::paths::Paths;
use crate::util::table::print_table;
use anyhow::Result;
use serde::Serialize;
use std::process::ExitCode;

#[derive(Serialize)]
struct TokenView {
    name: String,
    host: String,
    org: String,
    repos: Vec<String>,
    username: String,
    backend: String,
    enabled: bool,
    state: &'static str,
    expires: Option<String>,
    note: Option<String>,
}

fn build_views(config: &Config) -> Vec<TokenView> {
    let today = today();
    config
        .tokens
        .iter()
        .map(|(name, entry)| {
            let expired = entry
                .expires
                .as_deref()
                .and_then(|value| parse_date(value).ok())
                .is_some_and(|date| date < today);
            let state = if !entry.enabled {
                "disabled"
            } else if expired {
                "expired"
            } else {
                "enabled"
            };
            TokenView {
                name: name.clone(),
                host: entry.host.clone(),
                org: entry.org.clone(),
                repos: entry.repos.clone(),
                username: entry.username.clone(),
                backend: entry.backend.as_str().to_string(),
                enabled: entry.enabled,
                state,
                expires: entry.expires.clone(),
                note: entry.note.clone(),
            }
        })
        .collect()
}

pub fn run(args: TokenListArgs) -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let config = config_store::load(&paths)?;
    let views = config.as_ref().map(build_views).unwrap_or_default();

    if args.json {
        println!("{}", serde_json::to_string_pretty(&views)?);
        return Ok(ExitCode::SUCCESS);
    }
    if views.is_empty() {
        println!("no tokens configured for this machine (add one with: gittok token add <org>)");
        return Ok(ExitCode::SUCCESS);
    }

    let headers = [
        "NAME", "HOST", "ORG", "REPOS", "USERNAME", "BACKEND", "STATE", "EXPIRES", "NOTE",
    ];
    let rows: Vec<Vec<String>> = views
        .iter()
        .map(|view| {
            vec![
                view.name.clone(),
                view.host.clone(),
                view.org.clone(),
                if view.repos.is_empty() {
                    "all".to_string()
                } else {
                    view.repos.join(",")
                },
                view.username.clone(),
                view.backend.clone(),
                view.state.to_string(),
                view.expires.clone().unwrap_or_else(|| "-".to_string()),
                view.note.clone().unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    print_table(&headers, &rows);
    Ok(ExitCode::SUCCESS)
}
