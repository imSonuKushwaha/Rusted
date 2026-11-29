# CLI — `crates/rusted_cli`

Source: `docs/cli.md`. Binary `rusted`; uses `rusted_lexer` directly until `rusted_engine` exists.

## Commands

| Command | Exit |
|---|---|
| `rusted`, `--version`, `-V` → version | 0 |
| `--help`, `-h` → usage | 0 |
| `--tokens FILE` → token stream | 0; 1 on read or lex error |
| `rusted FILE` → "running JavaScript is not implemented yet" | 1 |
| anything else → error + usage | 2 |

## Output

- `--tokens`: one line per token, `{line:>4}:{col:<3} {TokenKind Display}`; 1-based, columns in chars; ends with `Eof`.
- Errors to stderr, rustc style: `error: …`, ` --> path:line:col`, source line, caret underline. Span past line end → underline to line end; empty span → one caret. Tokens before the error still go to stdout.

## Files

`src/main.rs`: argument matching, `print_tokens`, `render_error`.
