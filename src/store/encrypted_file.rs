use crate::store::keycodec::encode_key;
use crate::util::fs::write_private_atomic;
use crate::util::paths::Paths;
use age::secrecy::ExposeSecret;
use anyhow::{Context, Result, anyhow};
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

fn identity_path(paths: &Paths) -> PathBuf {
    paths.data_dir().join("identity.txt")
}

fn secret_path(paths: &Paths, key: &str) -> PathBuf {
    paths
        .data_dir()
        .join("secrets")
        .join(format!("{}.age", encode_key(key)))
}

fn load_identity(paths: &Paths) -> Result<age::pq::Identity> {
    let path = identity_path(paths);
    let text = Zeroizing::new(
        fs::read_to_string(&path)
            .with_context(|| format!("reading age identity {}", path.display()))?,
    );
    text.trim()
        .parse::<age::pq::Identity>()
        .map_err(|err| anyhow!("invalid age identity in {}: {err}", path.display()))
}

fn load_or_create_identity(paths: &Paths) -> Result<age::pq::Identity> {
    let path = identity_path(paths);
    if path.exists() {
        return load_identity(paths);
    }
    let identity = age::pq::Identity::generate();
    let serialized = identity.to_string();
    write_private_atomic(&path, serialized.expose_secret().as_bytes())
        .with_context(|| format!("writing age identity {}", path.display()))?;
    Ok(identity)
}

pub fn set(paths: &Paths, key: &str, secret: &str) -> Result<()> {
    let identity = load_or_create_identity(paths)?;
    let recipient = identity.to_public();
    let ciphertext = age::encrypt(&recipient, secret.as_bytes())
        .map_err(|err| anyhow!("encrypting secret failed: {err}"))?;
    let path = secret_path(paths, key);
    write_private_atomic(&path, &ciphertext)
        .with_context(|| format!("writing encrypted secret {}", path.display()))
}

pub fn get(paths: &Paths, key: &str) -> Result<Option<Zeroizing<String>>> {
    let path = secret_path(paths, key);
    if !path.exists() {
        return Ok(None);
    }
    let identity = load_identity(paths)?;
    let ciphertext =
        fs::read(&path).with_context(|| format!("reading encrypted secret {}", path.display()))?;
    let plaintext = Zeroizing::new(
        age::decrypt(&identity, &ciphertext)
            .map_err(|err| anyhow!("decrypting {} failed: {err}", path.display()))?,
    );
    let text = std::str::from_utf8(&plaintext)
        .with_context(|| format!("stored secret {} is not valid UTF-8", path.display()))?;
    Ok(Some(Zeroizing::new(text.to_owned())))
}

pub fn delete(paths: &Paths, key: &str) -> Result<()> {
    let path = secret_path(paths, key);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err).with_context(|| format!("deleting {}", path.display())),
    }
}
