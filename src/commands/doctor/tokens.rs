use crate::commands::report::Reporter;
use crate::domain::date::parse_date;
use crate::domain::token::TokenEntry;
use crate::store;
use crate::util::paths::Paths;

pub fn check_token(
    report: &mut Reporter,
    paths: &Paths,
    name: &str,
    entry: &TokenEntry,
    today: time::Date,
) {
    let mut problems: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();

    let secret_key = entry.secret_key(name);
    match store::get_secret(paths, entry.backend, &secret_key) {
        Ok(Some(_)) => {}
        Ok(None) => problems.push(format!(
            "secret missing in {} backend",
            entry.backend.as_str()
        )),
        Err(err) => problems.push(format!(
            "cannot read secret from {} backend: {err:#}",
            entry.backend.as_str()
        )),
    }
    if !entry.enabled {
        notes.push("disabled on this machine".to_string());
    }
    if entry.enabled
        && let Some(expires) = &entry.expires
    {
        match parse_date(expires) {
            Ok(date) if date < today => problems.push(format!("expired since {expires}")),
            Ok(date) if (date - today).whole_days() <= 14 => {
                notes.push(format!("expires soon ({expires})"));
            }
            Ok(_) => {}
            Err(_) => problems.push(format!("invalid expiry date '{expires}'")),
        }
    }

    let repos = if entry.repos.is_empty() {
        "all".to_string()
    } else {
        entry.repos.join(", ")
    };
    let label = format!(
        "token '{name}' ({}/{}; repos: {repos}; {})",
        entry.host,
        entry.org,
        entry.backend.as_str()
    );
    if !problems.is_empty() {
        let suffix = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join("; "))
        };
        report.fail(format!("{label}: {}{suffix}", problems.join("; ")));
    } else if !notes.is_empty() {
        report.warn(format!("{label}: {}", notes.join("; ")));
    } else {
        report.ok(format!("{label}: enabled, secret present"));
    }
}
