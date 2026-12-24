//! Binary entrypoint for `y2j`.

use std::env;
use std::io;
use std::process::ExitCode;

use y2j::cli::{CliAction, USAGE, parse_args, run};

fn main() -> ExitCode {
    match parse_args(env::args_os().skip(1)) {
        Ok(CliAction::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(CliAction::Version) => {
            println!("y2j {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(CliAction::Run(config)) => {
            let stdin = io::stdin().lock();
            let stdout = io::stdout().lock();
            if let Err(err) = run(&config, stdin, stdout) {
                eprintln!("y2j: {err}");
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(err) => {
            eprintln!("y2j: {err}\n");
            eprint!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}
