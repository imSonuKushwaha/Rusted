//! Command-line entry point for the Rusted JavaScript engine.
//!
//! Usage: `rusted [FILE]`. With a file path, reads the file and reports its size.
//! With no arguments, prints the version.

use std::env;
use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    match args.get(1) {
        None => {
            println!("rusted {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(path) => match fs::read_to_string(path) {
            Ok(source) => {
                println!("read {} bytes from {path}", source.len());
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: cannot read {path}: {err}");
                ExitCode::FAILURE
            }
        },
    }
}
