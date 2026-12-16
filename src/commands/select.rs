use crate::cli::OrgArgs;
use crate::domain::config::Config;
use crate::domain::naming::{clean_host, normalize_org, normalize_token_name};
use anyhow::{Result, bail};

pub struct OrgScope {
    pub host: String,
    pub org: String,
}

pub fn scope_from_args(args: &OrgArgs) -> Result<OrgScope> {
    Ok(OrgScope {
        host: clean_host(&args.host)?,
        org: normalize_org(&args.org)?,
    })
}

pub fn resolve_token_name(config: &Config, scope: &OrgScope, name: Option<&str>) -> Result<String> {
    if let Some(raw) = name {
        let token_name = normalize_token_name(raw)?;
        let Some(entry) = config.tokens.get(&token_name) else {
            bail!("no token named '{token_name}'");
        };
        if entry.host != scope.host || entry.org != scope.org {
            bail!(
                "token '{token_name}' belongs to {}/{}",
                entry.host,
                entry.org
            );
        }
        return Ok(token_name);
    }

    let matches: Vec<&str> = config
        .tokens
        .iter()
        .filter(|(_, entry)| entry.host == scope.host && entry.org == scope.org)
        .map(|(token_name, _)| token_name.as_str())
        .collect();
    match matches.as_slice() {
        [] => bail!("no token configured for {}/{}", scope.host, scope.org),
        [only] => Ok((*only).to_string()),
        many => bail!(
            "multiple tokens configured for {}/{}: {}; pass --name <name>",
            scope.host,
            scope.org,
            many.join(", ")
        ),
    }
}
