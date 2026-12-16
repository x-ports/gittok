use anyhow::{Result, anyhow, bail};
use zeroize::Zeroizing;

pub const KEYRING_SERVICE: &str = "gittok";

fn entry(key: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, key).map_err(|err| anyhow!("keyring unavailable: {err}"))
}

pub fn probe() -> Result<()> {
    let probe_key = "gittok-probe";
    let probe = entry(probe_key)?;
    probe
        .set_password("probe")
        .map_err(|err| anyhow!("keyring write failed: {err}"))?;
    let value = probe
        .get_password()
        .map_err(|err| anyhow!("keyring read failed: {err}"))?;
    let _ = probe.delete_credential();
    if value != "probe" {
        bail!("keyring roundtrip returned unexpected data");
    }
    Ok(())
}

pub fn set(key: &str, secret: &str) -> Result<()> {
    entry(key)?
        .set_password(secret)
        .map_err(|err| anyhow!("storing secret in keyring failed: {err}"))
}

pub fn get(key: &str) -> Result<Option<Zeroizing<String>>> {
    match entry(key)?.get_password() {
        Ok(secret) => Ok(Some(Zeroizing::new(secret))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(anyhow!("reading secret from keyring failed: {err}")),
    }
}

pub fn delete(key: &str) -> Result<()> {
    match entry(key)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(anyhow!("deleting secret from keyring failed: {err}")),
    }
}
