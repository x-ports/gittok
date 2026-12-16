use crate::cli::TokenAddArgs;
use crate::config as config_store;
use crate::domain::date::{today, validate_expiry};
use crate::domain::naming::{
    clean_host, normalize_org, normalize_repo_pattern, normalize_token_name, normalize_username,
};
use crate::domain::token::{Backend, TokenEntry};
use crate::store::{self, BackendChoice};
use crate::util::input::read_token;
use crate::util::paths::Paths;
use anyhow::{Context, Result, bail};
use std::process::ExitCode;
use zeroize::Zeroizing;

pub fn run(args: TokenAddArgs) -> Result<ExitCode> {
    let paths = Paths::discover()?;
    let host = clean_host(&args.host)?;
    let org = normalize_org(&args.org)?;
    let token_name = normalize_token_name(args.name.as_deref().unwrap_or(org.as_str()))?;
    let username = normalize_username(&args.username)?;
    if let Some(expires) = &args.expires {
        validate_expiry(expires, today())?;
    }
    let note = normalize_note(args.note.as_deref())?;
    let repos = normalize_patterns(&args.repos)?;

    let mut config = config_store::load_or_default(&paths)?;
    config_store::ensure_machine(&mut config);
    let existing = config.tokens.get(&token_name).cloned();
    if let Some(current) = &existing {
        if current.host != host || current.org != org {
            bail!(
                "token name '{token_name}' is already used by {}/{}; choose another --name",
                current.host,
                current.org
            );
        }
        if !args.force {
            bail!(
                "token '{token_name}' already exists for {host}/{org}; use --force to rotate it or pass a different --name"
            );
        }
    }

    let (backend, backend_note) = store::resolve_backend(BackendChoice::from(args.backend))?;
    if let Some(message) = backend_note {
        eprintln!("note: {message}");
    }
    let token = read_token(args.token_stdin)?;
    if token.starts_with("ghp_") {
        eprintln!(
            "warning: this looks like a classic PAT; fine-grained tokens are recommended for per-org scoping"
        );
    }

    let enabled = existing.as_ref().map(|entry| entry.enabled).unwrap_or(true);
    let old_backend = existing.as_ref().map(|entry| entry.backend);
    let entry = TokenEntry {
        host: host.clone(),
        org: org.clone(),
        username,
        backend,
        enabled,
        repos,
        expires: args.expires.clone(),
        note,
    };
    let secret_key = entry.secret_key(&token_name);
    let old_secret = match old_backend {
        Some(old) => store::get_secret(&paths, old, &secret_key)
            .with_context(|| format!("reading existing secret for token '{token_name}'"))?,
        None => None,
    };

    store::set_secret(&paths, entry.backend, &secret_key, &token)?;
    let saved_backend = entry.backend;
    let repos_display = if entry.repos.is_empty() {
        "all".to_string()
    } else {
        entry.repos.join(", ")
    };
    let expires_display = entry.expires.clone();
    let rotated = existing.is_some();
    config.tokens.insert(token_name.clone(), entry);
    if let Err(err) = config_store::save(&paths, &config) {
        rollback(
            &paths,
            saved_backend,
            &secret_key,
            old_backend,
            old_secret.as_ref(),
        );
        return Err(err).context("saving config; token change was rolled back");
    }
    if let Some(old) = old_backend
        && old != saved_backend
    {
        let _ = store::delete_secret(&paths, old, &secret_key);
    }

    println!(
        "stored token '{token_name}' for {host}/{org} using the {} backend ({})",
        saved_backend.as_str(),
        paths.config_file().display()
    );
    println!("repositories: {repos_display}");
    if let Some(expires) = &expires_display {
        println!("expires: {expires}");
    }
    if rotated {
        println!("rotated existing token (enabled: {enabled})");
    }
    Ok(ExitCode::SUCCESS)
}

fn normalize_note(raw: Option<&str>) -> Result<Option<String>> {
    let Some(note) = raw.map(str::trim).filter(|note| !note.is_empty()) else {
        return Ok(None);
    };
    if note.chars().any(|c| c.is_control()) {
        bail!("note contains control characters");
    }
    Ok(Some(note.to_string()))
}

fn normalize_patterns(raw: &[String]) -> Result<Vec<String>> {
    let mut patterns: Vec<String> = Vec::new();
    for value in raw {
        let pattern = normalize_repo_pattern(value)?;
        if !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
    Ok(patterns)
}

fn rollback(
    paths: &Paths,
    new_backend: Backend,
    key: &str,
    old_backend: Option<Backend>,
    old_secret: Option<&Zeroizing<String>>,
) {
    match (old_backend, old_secret) {
        (Some(old), Some(secret)) if old == new_backend => {
            let _ = store::set_secret(paths, old, key, secret);
        }
        _ => {
            let _ = store::delete_secret(paths, new_backend, key);
        }
    }
}
