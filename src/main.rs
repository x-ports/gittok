use clap::Parser;
use gittok::cli::Cli;
use gittok::commands;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    match real_main() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn real_main() -> anyhow::Result<ExitCode> {
    let mut args: Vec<OsString> = std::env::args_os().collect();
    let invoked_as_helper = args
        .first()
        .and_then(|arg| Path::new(arg).file_name())
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "git-credential-gittok");
    if invoked_as_helper {
        args.insert(1, OsString::from("git-credential"));
    }
    let cli = Cli::parse_from(args);
    commands::run(cli)
}
