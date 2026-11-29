# Lexer — `crates/rusted_lexer`

Source: `docs/lexer.md`. ES5 text → tokens. No dependencies.

## API

- `tokenize(&str) -> Result<Vec<Token>, LexError>` — all tokens, last is `Eof`, stops at first error.
- `Lexer::new(&str)` + `next_token()` — on demand; `Eof` repeats after end; unusable after an error; panics on sources ≥ 4 GiB.
- `Token { kind, span, newline_before }`.
- `TokenKind`: `Identifier(String)`, `Keyword(Keyword)`, `Null`, `True`, `False`, `Number(f64)`, `String(String)` (decoded), `Punct(Punct)`, `Eof`.
- `Keyword` (26, `lookup`, `as_str`); `Punct` (48, `as_str`; `LONGEST_FIRST` table is crate-private).
- `Span { start: u32, end: u32 }` byte range; `LineIndex::line_col` → 1-based `LineCol`, columns count chars; `line_text(line)`.

## Rules

- Identifiers: start `$` `_` or `is_alphabetic`; continue with `is_alphanumeric`, ZWNJ, ZWJ. Future reserved words (`class`, `let`, …) are **identifiers** — parser rejects them.
- Numbers: int, decimal (`.5`, `1.`), exponent, hex. Decimal via Rust `f64` parse; hex via `u128` up to 32 digits. Number followed by id char or digit → `InvalidNumber`.
- Strings: `\n \t \r \b \f \v \0 \xHH \uHHHH`, surrogate pairs joined, line continuation, identity escapes.
- Punctuators: longest match first.
- Whitespace includes Unicode Zs, NBSP, BOM; **U+0085 is an error**. Line terminators: LF, CR, CRLF, U+2028, U+2029.
- `newline_before` is true when a line terminator (also inside `/* */`) precedes the token — used for ASI.

## Errors (`LexErrorKind`)

| Kind | Trigger |
|---|---|
| `UnexpectedChar(c)` | `#` `@` `` ` `` `\` U+0085 |
| `UnterminatedString` | no closing quote before line break / EOF |
| `UnterminatedComment` | `/*` without `*/` (span = the `/*`) |
| `InvalidEscape` | `\x4`, `\u12`, `\8`, `\9` |
| `LoneSurrogate` | unpaired `\uD800`–`\uDFFF` |
| `LegacyOctal` | `010`, `08`, `"\1"`, `"\01"` |
| `InvalidNumber` | `0x`, `1e`, `1e+`, `3in`, `1_000` |

## Known limits

- **No regex literals** — `/` is always division; parser must re-scan.
- No `\u` escapes in identifiers.
- Legacy octal rejected, not converted.
- Lone surrogates rejected (Rust `String`).
- Identifier tables approximate Unicode ID_Start/ID_Continue.
- No template literals (ES2015).

## Files

`lib.rs` exports · `lexer.rs` lexer + tests · `token.rs` kinds/keywords/punctuators · `span.rs` · `line_index.rs` · `error.rs`.
