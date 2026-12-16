pub mod conflicts;
pub mod pattern;

pub use conflicts::{Conflict, find_conflicts};

use crate::domain::config::Config;
use crate::domain::naming::{normalize_host, validate_host, validate_org, validate_repo_name};
use crate::domain::token::TokenEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub org: String,
    pub repo: Option<String>,
}

impl Target {
    pub fn label(&self) -> String {
        match &self.repo {
            Some(repo) => format!("{}/{}/{}", self.host, self.org, repo),
            None => format!("{}/{}", self.host, self.org),
        }
    }
}

pub fn target_from_host_path(host_raw: &str, path: &str) -> Option<Target> {
    let host = normalize_host(host_raw);
    if host.is_empty() || validate_host(&host).is_err() {
        return None;
    }
    let trimmed = path.trim().trim_matches('/');
    let trimmed = trimmed.strip_suffix(".git").unwrap_or(trimmed);
    let mut parts = trimmed.split('/');
    let org_raw = parts.next()?;
    let org = org_raw.to_ascii_lowercase();
    if validate_org(&org).is_err() {
        return None;
    }
    let repo = match parts.next() {
        Some(raw) if !raw.is_empty() => {
            let lower = raw.to_ascii_lowercase();
            if validate_repo_name(&lower).is_err() {
                return None;
            }
            Some(lower)
        }
        _ => None,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(Target { host, org, repo })
}

#[derive(Debug)]
pub enum Selection<'a> {
    Single {
        name: &'a str,
        entry: &'a TokenEntry,
    },
    Ambiguous {
        names: Vec<String>,
    },
    None,
}

pub fn select<'a>(config: &'a Config, target: &Target) -> Selection<'a> {
    let mut best_score: Option<u32> = None;
    let mut best: Vec<(&'a str, &'a TokenEntry)> = Vec::new();

    for (name, entry) in &config.tokens {
        if entry.host != target.host || entry.org != target.org {
            continue;
        }
        let Some(score) = pattern::entry_specificity(entry, target.repo.as_deref()) else {
            continue;
        };
        match best_score {
            Some(current) if score < current => {}
            Some(current) if score == current => best.push((name.as_str(), entry)),
            _ => {
                best_score = Some(score);
                best.clear();
                best.push((name.as_str(), entry));
            }
        }
    }

    let mut best = best.into_iter();
    match (best.next(), best.next()) {
        (None, _) => Selection::None,
        (Some((name, entry)), None) => Selection::Single { name, entry },
        (Some((first, _)), Some((second, _))) => {
            let mut names = vec![first.to_string(), second.to_string()];
            names.extend(best.map(|(name, _)| name.to_string()));
            Selection::Ambiguous { names }
        }
    }
}
