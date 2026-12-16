use gittok::domain::token::Backend;
use gittok::store::{delete_secret, get_secret, set_secret};
use gittok::util::paths::Paths;

fn test_paths(dir: &tempfile::TempDir) -> Paths {
    Paths::from_roots(dir.path().join("config"), dir.path().join("data"))
}

#[cfg(unix)]
fn mode(path: &std::path::Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn file_backend_roundtrips_and_encrypts_at_rest() {
    let dir = tempfile::tempdir().unwrap();
    let paths = test_paths(&dir);
    let key = "github.com/orga/orga";
    let secret = "github_pat_test_secret_value_123";

    assert!(get_secret(&paths, Backend::File, key).unwrap().is_none());
    set_secret(&paths, Backend::File, key, secret).unwrap();

    let loaded = get_secret(&paths, Backend::File, key).unwrap().unwrap();
    assert_eq!(loaded.as_str(), secret);

    let secrets_dir = paths.data_dir().join("secrets");
    let files: Vec<_> = std::fs::read_dir(&secrets_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1);
    let raw = std::fs::read(&files[0]).unwrap();
    assert!(
        !raw.windows(secret.len())
            .any(|window| window == secret.as_bytes())
    );
    assert!(!String::from_utf8_lossy(&raw).contains(secret));

    #[cfg(unix)]
    {
        assert_eq!(mode(&files[0]), 0o600);
        assert_eq!(mode(&paths.data_dir().join("identity.txt")), 0o600);
        assert_eq!(mode(paths.data_dir()), 0o700);
    }

    delete_secret(&paths, Backend::File, key).unwrap();
    assert!(get_secret(&paths, Backend::File, key).unwrap().is_none());
    delete_secret(&paths, Backend::File, key).unwrap();
}

#[test]
fn file_backend_isolates_tokens_by_name_and_org() {
    let dir = tempfile::tempdir().unwrap();
    let paths = test_paths(&dir);
    set_secret(&paths, Backend::File, "github.com/orga/orga", "token-a").unwrap();
    set_secret(&paths, Backend::File, "github.com/orga/ci", "token-ci").unwrap();
    set_secret(&paths, Backend::File, "github.com/orgb/orgb", "token-b").unwrap();

    assert_eq!(
        get_secret(&paths, Backend::File, "github.com/orga/orga")
            .unwrap()
            .unwrap()
            .as_str(),
        "token-a"
    );
    assert_eq!(
        get_secret(&paths, Backend::File, "github.com/orga/ci")
            .unwrap()
            .unwrap()
            .as_str(),
        "token-ci"
    );
    assert_eq!(
        get_secret(&paths, Backend::File, "github.com/orgb/orgb")
            .unwrap()
            .unwrap()
            .as_str(),
        "token-b"
    );

    delete_secret(&paths, Backend::File, "github.com/orga/ci").unwrap();
    assert!(
        get_secret(&paths, Backend::File, "github.com/orga/ci")
            .unwrap()
            .is_none()
    );
    assert_eq!(
        get_secret(&paths, Backend::File, "github.com/orga/orga")
            .unwrap()
            .unwrap()
            .as_str(),
        "token-a"
    );
}
