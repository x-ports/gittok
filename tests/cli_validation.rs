mod common;

use common::*;

#[test]
fn rejects_invalid_token_input_and_arguments() {
    let sandbox = Sandbox::new();
    sandbox.ok(&["init", "--machine", "testbox"]);

    let empty = sandbox.run_stdin(&["token", "add", "orga", "--backend", "file"], "\n");
    assert!(!empty.status.success());
    assert!(stderr(&empty).contains("no token"));

    let spaces = sandbox.run_stdin(
        &["token", "add", "orga", "--backend", "file"],
        "part1 part2\n",
    );
    assert!(!spaces.status.success());
    assert!(stderr(&spaces).contains("whitespace"));

    let past = sandbox.run_stdin(
        &[
            "token",
            "add",
            "orga",
            "--backend",
            "file",
            "--expires",
            "2000-01-01",
        ],
        "token\n",
    );
    assert!(!past.status.success());
    assert!(stderr(&past).contains("past"));

    let invalid = [
        vec!["token", "add", "bad/org", "--backend", "file"],
        vec!["token", "add", "orga", "--backend", "file", "--repo", "a/b"],
        vec!["token", "add", "orga", "--backend", "file", "--repo", "a**"],
        vec![
            "token",
            "add",
            "orga",
            "--backend",
            "file",
            "--name",
            "bad name",
        ],
        vec![
            "token",
            "add",
            "orga",
            "--host",
            "https://github.com",
            "--backend",
            "file",
        ],
    ];
    for args in invalid {
        let output = sandbox.run_stdin(&args, "token\n");
        assert!(!output.status.success(), "{args:?} unexpectedly succeeded");
    }

    let output = sandbox.run(&["allow", "missing"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("no token configured"),
        "{}",
        stderr(&output)
    );

    let list = stdout(&sandbox.ok(&["token", "list"]));
    assert!(list.contains("no tokens configured"), "{list}");
}

#[test]
fn rejects_invalid_or_legacy_config_files() {
    let sandbox = Sandbox::new();
    let config_path = sandbox.config_path();
    std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();

    let legacy = "version = 1\nmachine = \"old\"\n[tokens]\n";
    std::fs::write(&config_path, legacy).unwrap();
    let output = sandbox.run(&["token", "list"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("unsupported config version 1"),
        "{}",
        stderr(&output)
    );

    let uppercase = r#"
version = 2
machine = "testbox"

[tokens.orga]
host = "github.com"
org = "Orga"
backend = "file"
"#;
    std::fs::write(&config_path, uppercase).unwrap();
    let output = sandbox.run(&["token", "list"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("invalid config"),
        "{}",
        stderr(&output)
    );

    let bad_name = r#"
version = 2
machine = "testbox"

[tokens."BadName"]
host = "github.com"
org = "orga"
backend = "file"
"#;
    std::fs::write(&config_path, bad_name).unwrap();
    let output = sandbox.run(&["token", "list"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("token name"),
        "{}",
        stderr(&output)
    );
}
