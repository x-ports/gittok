use anyhow::{Context, Result, bail};
use std::io::{IsTerminal, Read};
use zeroize::Zeroizing;

pub fn read_token(force_stdin: bool) -> Result<Zeroizing<String>> {
    let stdin = std::io::stdin();
    let raw = if force_stdin || !stdin.is_terminal() {
        let mut buffer = Zeroizing::new(String::new());
        stdin
            .lock()
            .read_to_string(&mut buffer)
            .context("reading token from stdin")?;
        buffer
    } else {
        Zeroizing::new(
            rpassword::prompt_password("GitHub token (input hidden): ")
                .context("reading token from terminal")?,
        )
    };
    let token = raw.trim();
    if token.is_empty() {
        bail!("no token provided (pipe it on stdin or run interactively)");
    }
    if token.chars().any(|c| c.is_whitespace() || c.is_control()) {
        bail!("token contains whitespace or control characters");
    }
    Ok(Zeroizing::new(token.to_string()))
}
