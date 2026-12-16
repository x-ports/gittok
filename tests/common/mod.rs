#![allow(dead_code)]

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

pub const BIN: &str = env!("CARGO_BIN_EXE_gittok");

pub struct Sandbox {
    _dir: tempfile::TempDir,
    pub home: PathBuf,
    pub xdg_config: PathBuf,
    pub xdg_data: PathBuf,
}

impl Sandbox {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let xdg_config = dir.path().join("xdg-config");
        let xdg_data = dir.path().join("xdg-data");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&xdg_config).unwrap();
        std::fs::create_dir_all(&xdg_data).unwrap();
        Self {
            _dir: dir,
            home,
            xdg_config,
            xdg_data,
        }
    }

    pub fn command(&self, program: &str, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command
            .args(args)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.xdg_config)
            .env("XDG_DATA_HOME", &self.xdg_data)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("GIT_CONFIG_GLOBAL")
            .env_remove("GIT_CONFIG_SYSTEM");
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(BIN, args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    pub fn run_stdin(&self, args: &[&str], input: &str) -> Output {
        self.run_program_with_stdin(BIN, args, input)
    }

    fn run_program_with_stdin(&self, program: &str, args: &[&str], input: &str) -> Output {
        let mut child = self
            .command(program, args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    pub fn git(&self, args: &[&str]) -> Output {
        self.command("git", args).output().unwrap()
    }

    pub fn git_stdin(&self, args: &[&str], input: &str) -> Output {
        self.run_program_with_stdin("git", args, input)
    }

    pub fn config_path(&self) -> PathBuf {
        self.xdg_config.join("gittok").join("config.toml")
    }

    pub fn data_dir(&self) -> PathBuf {
        self.xdg_data.join("gittok")
    }

    pub fn ok(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "command failed: {args:?}\nstdout: {}\nstderr: {}",
            stdout(&output),
            stderr(&output)
        );
        output
    }

    pub fn add_token(&self, args: &[&str], secret: &str) -> Output {
        let output = self.run_stdin(args, &format!("{secret}\n"));
        assert!(
            output.status.success(),
            "token add failed: {args:?}\nstdout: {}\nstderr: {}",
            stdout(&output),
            stderr(&output)
        );
        output
    }
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

pub fn stdout(output: &Output) -> String {
    text(&output.stdout)
}

pub fn stderr(output: &Output) -> String {
    text(&output.stderr)
}

pub fn credential_get(sandbox: &Sandbox, request: &str) -> Output {
    sandbox.run_stdin(&["git-credential", "get"], request)
}

pub fn https_request(host: &str, path: &str) -> String {
    format!("protocol=https\nhost={host}\npath={path}\n\n")
}
