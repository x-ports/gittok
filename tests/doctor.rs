mod common;

use common::*;

#[test]
fn doctor_tracks_uninitialized_git_disabled_and_expired_state() {
    let sandbox = Sandbox::new();

    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    assert!(stdout(&doctor).contains("config not found"));

    sandbox.ok(&["init", "--machine", "testbox"]);
    sandbox.add_token(
        &[
            "token",
            "add",
            "orga",
            "--backend",
            "file",
            "--expires",
            "2099-01-01",
        ],
        "secret_a",
    );

    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    assert!(
        stdout(&doctor).contains("not configured"),
        "{}",
        stdout(&doctor)
    );
    assert!(
        stdout(&doctor).contains("useHttpPath"),
        "{}",
        stdout(&doctor)
    );

    let setup = sandbox.run(&["setup-git"]);
    assert!(setup.status.success(), "{}", stderr(&setup));

    let doctor = sandbox.run(&["doctor"]);
    assert!(doctor.status.success(), "{}", stdout(&doctor));
    assert!(stdout(&doctor).contains("token 'orga'"));
    assert!(stdout(&doctor).contains("secret present"));

    sandbox.ok(&["deny", "orga"]);
    let doctor = sandbox.run(&["doctor"]);
    assert!(doctor.status.success(), "{}", stdout(&doctor));
    assert!(stdout(&doctor).contains("disabled"));
    sandbox.ok(&["allow", "orga"]);

    let config_path = sandbox.config_path();
    let original = std::fs::read_to_string(&config_path).unwrap();
    let expired = original.replace("2099-01-01", "2000-01-01");
    assert_ne!(original, expired);
    std::fs::write(&config_path, expired).unwrap();

    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    assert!(
        stdout(&doctor).contains("expired since 2000-01-01"),
        "{}",
        stdout(&doctor)
    );

    let output = credential_get(&sandbox, &https_request("github.com", "orga/repo.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("expired"));
}

#[test]
fn doctor_detects_conflicts_and_missing_secrets() {
    let sandbox = Sandbox::new();
    sandbox.ok(&["init", "--machine", "testbox"]);
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "one",
            "--backend",
            "file",
            "--repo",
            "app-*",
        ],
        "secret_one",
    );
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "two",
            "--backend",
            "file",
            "--repo",
            "app-*",
        ],
        "secret_two",
    );
    assert!(sandbox.run(&["setup-git"]).status.success());

    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    let out = stdout(&doctor);
    assert!(out.contains("token conflict"), "{out}");
    assert!(out.contains("'one'") && out.contains("'two'"), "{out}");
    assert!(out.contains("app-*"), "{out}");

    let output = credential_get(&sandbox, &https_request("github.com", "acme/app-x.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("ambiguous"), "{}", stderr(&output));

    sandbox.ok(&["token", "remove", "acme", "--name", "two"]);
    let doctor = sandbox.run(&["doctor"]);
    assert!(doctor.status.success(), "{}", stdout(&doctor));

    let secrets_dir = sandbox.data_dir().join("secrets");
    for entry in std::fs::read_dir(&secrets_dir).unwrap() {
        std::fs::remove_file(entry.unwrap().path()).unwrap();
    }
    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    assert!(
        stdout(&doctor).contains("secret missing"),
        "{}",
        stdout(&doctor)
    );

    let output = credential_get(&sandbox, &https_request("github.com", "acme/app-x.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("no stored secret"));
}
