//! Binary entrypoint for `rust-project-template`.

use std::env;
use std::process::ExitCode;

use rust_project_template::greet;

fn main() -> ExitCode {
    let name = env::args().nth(1).unwrap_or_else(|| String::from("world"));

    match greet(&name) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
