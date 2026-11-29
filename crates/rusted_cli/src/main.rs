//! Command-line entry point for the Rusted JavaScript engine.
//!
//! ```text
//! rusted --tokens FILE   print the token stream of FILE
//! rusted --version       print the version
//! rusted --help          print usage
//! ```

use std::env;
use std::fs;
use std::process::ExitCode;

use rusted_lexer::{LexError, Lexer, LineIndex, TokenKind};

const USAGE: &str = "\
Usage:
  rusted --tokens FILE   print the token stream of FILE
  rusted --version       print the version
  rusted --help          print this help";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        [] | ["--version" | "-V"] => {
            println!("rusted {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--help" | "-h"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ["--tokens", path] => print_tokens(path),
        [path] if !path.starts_with('-') => {
            eprintln!(
                "error: running JavaScript is not implemented yet; \
                 use `rusted --tokens {path}` to see the token stream"
            );
            ExitCode::FAILURE
        }
        _ => {
            eprintln!("error: unrecognised arguments\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Lexes the file at `path` and prints one token per line as
/// `line:col  kind`. Stops at the first lexing error and prints it.
fn print_tokens(path: &str) -> ExitCode {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("error: cannot read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let index = LineIndex::new(&source);
    let mut lexer = Lexer::new(&source);

    loop {
        match lexer.next_token() {
            Ok(token) => {
                let pos = index.line_col(token.span.start);
                println!("{:>4}:{:<3} {}", pos.line, pos.col, token.kind);
                if token.kind == TokenKind::Eof {
                    return ExitCode::SUCCESS;
                }
            }
            Err(err) => {
                eprint!("{}", render_error(path, &index, &err));
                return ExitCode::FAILURE;
            }
        }
    }
}

/// Formats a lexing error with its location and the offending source line,
/// underlining the error span:
///
/// ```text
/// error: unterminated string literal
///  --> file.js:3:9
///   |
/// 3 | var s = 'abc
///   |         ^^^^
/// ```
fn render_error(path: &str, index: &LineIndex<'_>, err: &LexError) -> String {
    let pos = index.line_col(err.span.start);
    let line_text = index.line_text(pos.line);
    let gutter = pos.line.to_string().len();

    let line_chars = line_text.chars().count();
    let start_col = pos.col as usize - 1;
    let end = index.line_col(err.span.end);
    let end_col = if end.line == pos.line {
        end.col as usize - 1
    } else {
        line_chars
    };
    let width = end_col.saturating_sub(start_col).max(1);

    format!(
        "error: {err}\n\
         {pad}--> {path}:{line}:{col}\n\
         {pad} |\n\
         {line} | {line_text}\n\
         {pad} | {spaces}{carets}\n",
        pad = " ".repeat(gutter),
        line = pos.line,
        col = pos.col,
        spaces = " ".repeat(start_col),
        carets = "^".repeat(width),
    )
}
