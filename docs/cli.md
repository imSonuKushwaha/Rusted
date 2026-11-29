# Command line — `rusted`

The `rusted` binary, built from `crates/rusted_cli`. It currently exposes the lexer only; running JavaScript arrives with the interpreter.

## Commands

| Command | Does | Exit code |
|---|---|---|
| `rusted` | Prints the version | 0 |
| `rusted --version`, `-V` | Prints the version | 0 |
| `rusted --help`, `-h` | Prints usage | 0 |
| `rusted --tokens FILE` | Prints the token stream of FILE | 0, or 1 on a read or lexing error |
| `rusted FILE` | Says running is not implemented yet | 1 |
| anything else | Prints an error and usage | 2 |

From the repo root without installing: `cargo run -- --tokens examples/hello.js`.

## `--tokens` output

One token per line: `line:column`, then the token kind and value.

```
   2:1   Keyword function
   2:10  Identifier add
   2:13  Punct (
   3:3   Keyword return
   7:7   String "total: "
   8:1   Eof
```

- Lines and columns are 1-based. Columns count characters, so they match an editor.
- Strings are shown decoded and quoted, with Rust escaping for control characters.
- The last line is always `Eof`, unless an error stops the output first.

## Error output

Printed to stderr, in the style of the Rust compiler:

```
error: unterminated string literal
 --> bad.js:2:9
  |
2 | var s = "abc
  |         ^^^^
```

- The carets underline the error's span. A span running past the end of the line is underlined to the line's end; an empty span gets one caret.
- Tokens before the error are still printed to stdout.

Error kinds are listed in [lexer.md](lexer.md#errors).
