mod common;

use common::*;

fn sandbox_with_rules() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.ok(&["init", "--machine", "testbox"]);
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "acme-all",
            "--backend",
            "file",
        ],
        "secret_all",
    );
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
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "acme-deploy",
            "--backend",
            "file",
            "--repo",
            "deploy-prod",
            "--expires",
            "2099-01-01",
        ],
        "secret_deploy",
    );
    sandbox.add_token(
        &["token", "add", "beta", "--backend", "file"],
        "secret_beta",
    );
    sandbox
}

#[test]
fn selects_most_specific_token_per_repository() {
    let sandbox = sandbox_with_rules();

    let cases = [
        ("acme/deploy-prod.git", Some("password=secret_deploy")),
        ("acme/infra-db.git", Some("password=secret_infra")),
        ("acme/app.git", Some("password=secret_all")),
        ("acme/infra.git", Some("password=secret_all")),
        ("acme", Some("password=secret_all")),
        ("ACME/INFRA-DB.git", Some("password=secret_infra")),
        ("beta/repo.git", Some("password=secret_beta")),
        ("unknown/repo.git", None),
    ];
    for (path, expected) in cases {
        let output = credential_get(&sandbox, &https_request("github.com", path));
        assert!(output.status.success(), "{path}: {}", stderr(&output));
        let out = stdout(&output);
        match expected {
            Some(expected) => {
                assert!(out.contains(expected), "{path}: {out}");
                assert!(out.contains("username=x-access-token"), "{path}: {out}");
            }
            None => assert!(out.is_empty(), "{path}: {out}"),
        }
    }

    let other_host = credential_get(
        &sandbox,
        &https_request("ghe.example.com", "acme/infra-db.git"),
    );
    assert!(stdout(&other_host).is_empty());

    let via_url = credential_get(&sandbox, "url=https://github.com/acme/infra-db.git\n\n");
    assert!(via_url.status.success());
    assert!(stdout(&via_url).contains("password=secret_infra"));

    let http = credential_get(
        &sandbox,
        "protocol=http\nhost=github.com\npath=acme/infra-db.git\n\n",
    );
    assert!(stdout(&http).is_empty());
    assert!(stderr(&http).contains("non-https"));
}

#[test]
fn ambiguous_rules_fail_closed_without_broad_fallback() {
    let sandbox = sandbox_with_rules();
    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "acme-infra2",
            "--backend",
            "file",
            "--repo",
            "infra-*",
        ],
        "secret_infra2",
    );

    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).is_empty());
    let err = stderr(&output);
    assert!(err.contains("ambiguous"), "{err}");
    assert!(err.contains("acme-infra"), "{err}");
    assert!(err.contains("acme-infra2"), "{err}");

    let other_repo = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&other_repo).contains("password=secret_all"));
    let exact = credential_get(
        &sandbox,
        &https_request("github.com", "acme/deploy-prod.git"),
    );
    assert!(stdout(&exact).contains("password=secret_deploy"));

    sandbox.ok(&["token", "remove", "acme", "--name", "acme-infra2"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).contains("password=secret_infra"));

    sandbox.ok(&["deny", "acme", "--name", "acme-infra"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).is_empty(), "{}", stdout(&output));
    assert!(stderr(&output).contains("disabled"), "{}", stderr(&output));

    let other_repo = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&other_repo).contains("password=secret_all"));

    sandbox.ok(&["allow", "acme", "--name", "acme-infra"]);
    let output = credential_get(&sandbox, &https_request("github.com", "acme/infra-db.git"));
    assert!(stdout(&output).contains("password=secret_infra"));
}

#[test]
fn expired_specific_token_blocks_repo_and_rotation_updates_patterns() {
    let sandbox = sandbox_with_rules();

    let config_path = sandbox.config_path();
    let original = std::fs::read_to_string(&config_path).unwrap();
    let expired = original.replace("2099-01-01", "2000-01-01");
    assert_ne!(original, expired);
    std::fs::write(&config_path, expired).unwrap();

    let output = credential_get(
        &sandbox,
        &https_request("github.com", "acme/deploy-prod.git"),
    );
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("expired"), "{}", stderr(&output));

    let sibling = credential_get(
        &sandbox,
        &https_request("github.com", "acme/deploy-prod-2.git"),
    );
    assert!(stdout(&sibling).contains("password=secret_all"));

    sandbox.add_token(
        &[
            "token",
            "add",
            "acme",
            "--name",
            "acme-all",
            "--backend",
            "file",
            "--force",
            "--repo",
            "only-*",
        ],
        "secret_all2",
    );
    let no_match = credential_get(&sandbox, &https_request("github.com", "acme/app.git"));
    assert!(stdout(&no_match).is_empty());
    assert!(stderr(&no_match).is_empty());

    let only = credential_get(&sandbox, &https_request("github.com", "acme/only-one.git"));
    assert!(stdout(&only).contains("password=secret_all2"));
}
