use crate::domain::config::Config;
use crate::domain::token::TokenEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub host: String,
    pub org: String,
    pub first: String,
    pub second: String,
    pub reason: String,
}

pub fn find_conflicts(config: &Config) -> Vec<Conflict> {
    let mut entries: Vec<(&str, &TokenEntry)> = config
        .tokens
        .iter()
        .map(|(name, entry)| (name.as_str(), entry))
        .collect();
    entries.sort_by(|a, b| {
        (a.1.host.as_str(), a.1.org.as_str(), a.0).cmp(&(b.1.host.as_str(), b.1.org.as_str(), b.0))
    });

    let mut conflicts = Vec::new();
    for i in 0..entries.len() {
        for j in (i + 1)..entries.len() {
            let (first_name, first) = entries[i];
            let (second_name, second) = entries[j];
            if first.host != second.host || first.org != second.org {
                continue;
            }
            if first.has_catch_all() && second.has_catch_all() {
                conflicts.push(Conflict {
                    host: first.host.clone(),
                    org: first.org.clone(),
                    first: first_name.to_string(),
                    second: second_name.to_string(),
                    reason: "both match every repository".to_string(),
                });
                continue;
            }
            let duplicate = first
                .repos
                .iter()
                .find(|pattern| {
                    pattern.as_str() != "*" && second.repos.iter().any(|other| other == *pattern)
                })
                .cloned();
            if let Some(pattern) = duplicate {
                conflicts.push(Conflict {
                    host: first.host.clone(),
                    org: first.org.clone(),
                    first: first_name.to_string(),
                    second: second_name.to_string(),
                    reason: format!("both use repository pattern '{pattern}'"),
                });
            }
        }
    }
    conflicts
}
