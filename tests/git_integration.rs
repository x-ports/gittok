mod common;

use common::*;

fn sandbox_with_tokens() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.ok(&["init", "--machine", "testbox"]);
    sandbox.add_token(
        &["token", "add", "orga", "--backend", "file"],
        "git_pat_value_a",
    );
    sandbox.add_token(
        &[
            "token",
            "add",
            "orga",
            "--name",
            "special",
            "--backend",
            "file",
            "--repo",
            "special-*",
        ],
        "git_pat_value_special",
    );
    sandbox.add_token(
        &["token", "add", "orgb", "--backend", "file"],
        "git_pat_value_b",
    );
    sandbox
}

#[test]
fn setup_git_and_real_git_credential_fill_routes_by_repo() {
    let sandbox = sandbox_with_tokens();

    let store = sandbox.git(&["config", "--global", "--add", "credential.helper", "store"]);
    assert!(store.status.success(), "{}", stderr(&store));
    let scoped = sandbox.git(&[
        "config",
        "--global",
        "--add",
        "credential.https://github.com.helper",
        "!/usr/bin/gh auth git-credential",
    ]);
    assert!(scoped.status.success(), "{}", stderr(&scoped));

    let setup = sandbox.run(&["setup-git"]);
    assert!(setup.status.success(), "{}", stderr(&setup));
    let setup_out = stdout(&setup);
    assert!(setup_out.contains("store"), "{setup_out}");
    assert!(
        setup_out.contains("/usr/bin/gh auth git-credential"),
        "{setup_out}"
    );
    assert!(setup_out.contains("git-credential"), "{setup_out}");
    assert!(setup_out.contains("useHttpPath"), "{setup_out}");

    let scoped_after = sandbox.git(&[
        "config",
        "--global",
        "--get-all",
        "credential.https://github.com.helper",
    ]);
    assert!(
        !scoped_after.status.success() && stdout(&scoped_after).trim().is_empty(),
        "scoped helper still configured: {}",
        stdout(&scoped_after)
    );

    let helpers = sandbox.git(&["config", "--global", "--get-all", "credential.helper"]);
    let helpers_text = stdout(&helpers);
    let lines: Vec<&str> = helpers_text.lines().collect();
    assert_eq!(lines.len(), 2, "{helpers_text:?}");
    assert_eq!(lines[0], "");
    assert!(lines[1].ends_with("git-credential"), "{helpers_text:?}");

    let backup_path = sandbox
        .config_path()
        .parent()
        .unwrap()
        .join("git-helper-backup.txt");
    let backup = std::fs::read_to_string(&backup_path).unwrap();
    assert!(backup.contains("store"), "{backup}");
    assert!(
        backup.contains("/usr/bin/gh auth git-credential"),
        "{backup}"
    );

    let http_path = sandbox.git(&[
        "config",
        "--global",
        "--get",
        "credential.https://github.com.useHttpPath",
    ]);
    assert_eq!(stdout(&http_path).trim(), "true");

    let cases = [
        ("orga/repo.git", "git_pat_value_a"),
        ("orga/special-one.git", "git_pat_value_special"),
        ("orgb/repo.git", "git_pat_value_b"),
    ];
    for (path, secret) in cases {
        let fill = sandbox.git_stdin(
            &["credential", "fill"],
            &format!("protocol=https\nhost=github.com\npath={path}\n\n"),
        );
        assert!(
            fill.status.success(),
            "git credential fill failed for {path}\nstdout: {}\nstderr: {}",
            stdout(&fill),
            stderr(&fill)
        );
        let expected = format!("username=x-access-token\npassword={secret}\n");
        assert!(
            stdout(&fill).contains(&expected),
            "{path}: {}",
            stdout(&fill)
        );
    }

    let fill_url = sandbox.git_stdin(
        &["credential", "fill"],
        "url=https://github.com/orga/special-two.git\n\n",
    );
    assert!(fill_url.status.success(), "{}", stderr(&fill_url));
    assert!(
        stdout(&fill_url).contains("password=git_pat_value_special"),
        "{}",
        stdout(&fill_url)
    );

    let denied = sandbox.git_stdin(
        &["credential", "fill"],
        "protocol=https\nhost=github.com\npath=other/repo.git\n\n",
    );
    assert!(
        !denied.status.success(),
        "unmanaged org unexpectedly got credentials: {}",
        stdout(&denied)
    );

    let setup_again = sandbox.run(&["setup-git"]);
    assert!(setup_again.status.success());
    let helpers = sandbox.git(&["config", "--global", "--get-all", "credential.helper"]);
    assert_eq!(stdout(&helpers).lines().count(), 2);

    let doctor = sandbox.run(&["doctor"]);
    assert!(
        doctor.status.success(),
        "doctor failed\nstdout: {}\nstderr: {}",
        stdout(&doctor),
        stderr(&doctor)
    );
    assert!(stdout(&doctor).contains("git credential helper configured"));

    let scoped_again = sandbox.git(&[
        "config",
        "--global",
        "--add",
        "credential.https://github.com.helper",
        "!/usr/bin/gh auth git-credential",
    ]);
    assert!(scoped_again.status.success());
    let doctor = sandbox.run(&["doctor"]);
    assert!(!doctor.status.success());
    assert!(stdout(&doctor).contains("URL-scoped credential helpers"));

    let repair = sandbox.run(&["setup-git"]);
    assert!(repair.status.success(), "{}", stderr(&repair));
    let doctor = sandbox.run(&["doctor"]);
    assert!(doctor.status.success(), "{}", stdout(&doctor));
}
