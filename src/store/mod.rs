mod encrypted_file;
pub mod keycodec;
mod os_keyring;

use crate::domain::token::Backend;
use crate::util::paths::Paths;
use anyhow::Result;
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendChoice {
    Auto,
    Keyring,
    File,
}

impl From<BackendChoice> for Option<Backend> {
    fn from(choice: BackendChoice) -> Self {
        match choice {
            BackendChoice::Auto => None,
            BackendChoice::Keyring => Some(Backend::Keyring),
            BackendChoice::File => Some(Backend::File),
        }
    }
}

pub fn resolve_backend(choice: BackendChoice) -> Result<(Backend, Option<String>)> {
    match choice {
        BackendChoice::Keyring => {
            os_keyring::probe()?;
            Ok((Backend::Keyring, None))
        }
        BackendChoice::File => Ok((Backend::File, None)),
        BackendChoice::Auto => match os_keyring::probe() {
            Ok(()) => Ok((Backend::Keyring, None)),
            Err(err) => Ok((
                Backend::File,
                Some(format!(
                    "keyring unavailable ({err}); using encrypted file store instead"
                )),
            )),
        },
    }
}

pub fn set_secret(paths: &Paths, backend: Backend, key: &str, secret: &str) -> Result<()> {
    match backend {
        Backend::Keyring => os_keyring::set(key, secret),
        Backend::File => encrypted_file::set(paths, key, secret),
    }
}

pub fn get_secret(paths: &Paths, backend: Backend, key: &str) -> Result<Option<Zeroizing<String>>> {
    match backend {
        Backend::Keyring => os_keyring::get(key),
        Backend::File => encrypted_file::get(paths, key),
    }
}

pub fn delete_secret(paths: &Paths, backend: Backend, key: &str) -> Result<()> {
    match backend {
        Backend::Keyring => os_keyring::delete(key),
        Backend::File => encrypted_file::delete(paths, key),
    }
}
