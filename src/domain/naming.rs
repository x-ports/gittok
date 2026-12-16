use anyhow::{Result, bail};

pub fn normalize_host(raw: &str) -> String {
    let mut host = raw.trim().to_ascii_lowercase();
    if let Some(stripped) = host.strip_suffix(":443") {
        host = stripped.to_string();
    }
    host
}

pub fn clean_host(raw: &str) -> Result<String> {
    let host = normalize_host(raw);
    validate_host(&host)?;
    Ok(host)
}

pub fn validate_host(host: &str) -> Result<()> {
    if host.is_empty() || host.len() > 253 {
        bail!("invalid host '{host}'");
    }
    let shape_ok = host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
        && !host.starts_with('.')
        && !host.contains("..");
    if !shape_ok {
        bail!("invalid host '{host}'");
    }
    if normalize_host(host) != host {
        bail!("host '{host}' must be lowercase without :443");
    }
    Ok(())
}

fn org_shape_ok(org: &str) -> bool {
    !org.is_empty()
        && org.len() <= 100
        && !org.starts_with('-')
        && !org.ends_with('-')
        && org
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn normalize_org(raw: &str) -> Result<String> {
    let org = raw.trim().to_ascii_lowercase();
    validate_org(&org)?;
    Ok(org)
}

pub fn validate_org(org: &str) -> Result<()> {
    if !org_shape_ok(org) {
        bail!("invalid organization or user name '{org}'");
    }
    if org != org.to_ascii_lowercase() {
        bail!("organization '{org}' must be lowercase");
    }
    Ok(())
}

fn token_name_shape_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn normalize_token_name(raw: &str) -> Result<String> {
    let name = raw.trim().to_ascii_lowercase();
    validate_token_name(&name)?;
    Ok(name)
}

pub fn validate_token_name(name: &str) -> Result<()> {
    if !token_name_shape_ok(name) {
        bail!("invalid token name '{name}' (letters, digits, '.', '_', '-', max 64 chars)");
    }
    if name != name.to_ascii_lowercase() {
        bail!("token name '{name}' must be lowercase");
    }
    Ok(())
}

fn repo_shape_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn validate_repo_name(repo: &str) -> Result<()> {
    if !repo_shape_ok(repo) {
        bail!("invalid repository name '{repo}'");
    }
    if repo != repo.to_ascii_lowercase() {
        bail!("repository name '{repo}' must be lowercase");
    }
    Ok(())
}

fn pattern_shape_ok(pattern: &str) -> bool {
    !pattern.is_empty()
        && pattern.len() <= 100
        && !pattern.contains("**")
        && pattern
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '*'))
}

pub fn normalize_repo_pattern(raw: &str) -> Result<String> {
    let pattern = raw.trim().to_ascii_lowercase();
    validate_repo_pattern(&pattern)?;
    Ok(pattern)
}

pub fn validate_repo_pattern(pattern: &str) -> Result<()> {
    if !pattern_shape_ok(pattern) {
        bail!(
            "invalid repository pattern '{pattern}' (letters, digits, '.', '_', '-', '*'; no '**'; max 100 chars)"
        );
    }
    if pattern != pattern.to_ascii_lowercase() {
        bail!("repository pattern '{pattern}' must be lowercase");
    }
    Ok(())
}

pub fn normalize_username(raw: &str) -> Result<String> {
    let username = raw.trim();
    validate_username(username)?;
    Ok(username.to_string())
}

pub fn validate_username(username: &str) -> Result<()> {
    if username.is_empty()
        || username.trim() != username
        || username
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        bail!("invalid username");
    }
    Ok(())
}
