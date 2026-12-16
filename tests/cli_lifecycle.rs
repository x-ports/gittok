mod common;

use common::*;

#[test]
fn init_add_list_rotate_remove() {
    let sandbox = Sandbox::new();

    let init = sandbox.ok(&["init", "--machine", "testbox"]);
    assert!(stdout(&init).contains("machine: testbox"));
    assert!(sandbox.config_path().exists());
    let second_init = sandbox.ok(&["init", "--machine", "other"]);
    assert!(stdout(&second_init).contains("already exists"));

    sandbox.add_token(
        &[
            "token",
            "add",
            "Orga",
            "--backend",
            "file",
            "--expires",
            "2099-01-01",
            "--note",
            "laptop fine-grained PAT",
        ],
        "github_pat_secret_a",
    );

    let config_text = std::fs::read_to_string(sandbox.config_path()).unwrap();
    assert!(!config_text.contains("github_pat_secret"));
    assert!(config_text.contains("orga"), "{config_text}");

    let secrets_dir = sandbox.data_dir().join("secrets");
    let files: Vec<_> = std::fs::read_dir(&secrets_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1);
    for file in &files {
        let raw = std::fs::read(file).unwrap();
        assert!(!text(&raw).contains("github_pat_secret"));
    }

    let list_json = stdout(&sandbox.ok(&["token", "list", "--json"]));
    let parsed: serde_json::Value = serde_json::from_str(&list_json).unwrap();
    let entries = parsed.as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["name"], "orga");
    assert_eq!(entries[0]["org"], "orga");
    assert_eq!(entries[0]["state"], "enabled");
    assert_eq!(entries[0]["backend"], "file");
    assert_eq!(entries[0]["repos"].as_array().unwrap().len(), 0);
    assert!(!list_json.contains("github_pat_secret"));

    let list_table = stdout(&sandbox.ok(&["token", "list"]));
    assert!(list_table.contains("NAME"), "{list_table}");
    assert!(list_table.contains("orga"), "{list_table}");
    assert!(list_table.contains("all"), "{list_table}");
    assert!(!list_table.contains("github_pat_secret"));

    let duplicate = sandbox.run_stdin(&["token", "add", "orga", "--backend", "file"], "x\n");
    assert!(!duplicate.status.success());
    assert!(stderr(&duplicate).contains("already exists"));

    sandbox.add_token(
        &[
            "token",
            "add",
            "orga",
            "--name",
            "orga-ci",
            "--backend",
            "file",
            "--repo",
            "infra-*",
        ],
        "github_pat_secret_ci",
    );
    let list_json = stdout(&sandbox.ok(&["token", "list", "--json"]));
    let parsed: serde_json::Value = serde_json::from_str(&list_json).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);

    let name_conflict = sandbox.run_stdin(
        &[
            "token",
            "add",
            "beta",
            "--name",
            "orga-ci",
            "--backend",
            "file",
        ],
        "x\n",
    );
    assert!(!name_conflict.status.success());
    assert!(stderr(&name_conflict).contains("already used by github.com/orga"));

    sandbox.add_token(
        &["token", "add", "orga", "--backend", "file", "--force"],
        "github_pat_secret_a2",
    );
    let output = credential_get(&sandbox, &https_request("github.com", "orga/repo.git"));
    assert!(stdout(&output).contains("password=github_pat_secret_a2"));

    sandbox.ok(&["deny", "orga", "--name", "orga"]);
    let forced = sandbox.add_token(
        &["token", "add", "orga", "--backend", "file", "--force"],
        "github_pat_secret_a3",
    );
    assert!(stdout(&forced).contains("enabled: false"));
    let list_json = stdout(&sandbox.ok(&["token", "list", "--json"]));
    let parsed: serde_json::Value = serde_json::from_str(&list_json).unwrap();
    let default_entry = parsed
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == "orga")
        .unwrap();
    assert_eq!(default_entry["state"], "disabled");

    let output = credential_get(&sandbox, &https_request("github.com", "orga/repo.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("disabled"));
}

#[test]
fn allow_deny_remove_require_name_when_org_has_several_tokens() {
    let sandbox = Sandbox::new();
    sandbox.ok(&["init", "--machine", "testbox"]);
    sandbox.add_token(&["token", "add", "acme", "--backend", "file"], "secret_all");
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "acme-infra",
            "--backend",
            "file",
            "--repo",
            "infra-*",
        ],
        "secret_infra",
    );

    for args in [
        vec!["deny", "acme"],
        vec!["allow", "acme"],
        vec!["token", "remove", "acme"],
    ] {
        let output = sandbox.run(&args);
        assert!(!output.status.success(), "{args:?} unexpectedly succeeded");
        assert!(
            stderr(&output).contains("multiple tokens"),
            "{}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("acme-infra"),
            "{}",
            stderr(&output)
        );
    }

    sandbox.ok(&["deny", "acme", "--name", "acme-infra"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("disabled"), "{}", stderr(&output));
    let output = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&output).contains("password=secret_all"));

    let wrong_org = sandbox.run(&[
        "allow",
        "acme",
        "--name",
        "acme-infra",
        "--host",
        "ghe.example.com",
    ]);
    assert!(!wrong_org.status.success());
    assert!(
        stderr(&wrong_org).contains("belongs to"),
        "{}",
        stderr(&wrong_org)
    );

    sandbox.ok(&["allow", "acme", "--name", "acme-infra"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).contains("password=secret_infra"));

    sandbox.ok(&["token", "remove", "acme", "--name", "acme-infra"]);
    sandbox.ok(&["deny", "acme"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("disabled"));
    sandbox.ok(&["allow", "acme"]);
    sandbox.ok(&["token", "remove", "acme"]);

    let output = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&output).is_empty());
    let list = stdout(&sandbox.ok(&["token", "list"]));
    assert!(list.contains("no tokens configured"), "{list}");
}
