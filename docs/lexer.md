# Lexer — `rusted_lexer`

Turns ES5 source text into tokens. It is the first stage of the pipeline (see [ARCHITECTURE.md](ARCHITECTURE.md)) and has no dependencies.

## API

```rust
use rusted_lexer::{tokenize, Lexer, LineIndex, TokenKind};

// Whole file at once. Last token is always Eof. Stops at the first error.
let tokens = tokenize("var x = 1;")?;

// On demand: the parser pulls one token at a time.
let mut lexer = Lexer::new(source);
let token = lexer.next_token()?;

// Byte offset → line and column, for messages.
let index = LineIndex::new(source);
let pos = index.line_col(token.span.start); // pos.line, pos.col (1-based)
```

| Item | What it is |
|---|---|
| `tokenize(&str) -> Result<Vec<Token>, LexError>` | Lexes everything. |
| `Lexer::new(&str)` | On-demand lexer. Panics on sources of 4 GiB or more. |
| `Lexer::next_token()` | Next token. Returns `Eof` forever once the input ends. Not usable after an error. |
| `Token { kind, span, newline_before }` | One token. |
| `TokenKind` | `Identifier(String)`, `Keyword(Keyword)`, `Null`, `True`, `False`, `Number(f64)`, `String(String)`, `Punct(Punct)`, `Eof`. |
| `Keyword` | The 26 ES5 keywords. `Keyword::lookup(&str)`, `as_str()`. |
| `Punct` | The 48 ES5 punctuators. `as_str()`. |
| `Span { start, end }` | Half-open byte range, `u32`. `len()`, `is_empty()`, `text(&str)`. |
| `LineIndex` | Byte offset → `LineCol { line, col }`; `line_text(line)`. |
| `LexError { kind, span }` | First error found, with `Display`. |

## Tokens

### Identifiers and keywords

- An identifier starts with `$`, `_` or a Unicode letter, and continues with those, Unicode digits, ZWNJ (U+200C) or ZWJ (U+200D). `café`, `переменная` and `名前` are identifiers.
- The 26 ES5 keywords become `Keyword`: `break case catch continue debugger default delete do else finally for function if in instanceof new return switch this throw try typeof var void while with`.
- `null`, `true` and `false` get their own kinds.
- **Future reserved words** (`class`, `const`, `enum`, `export`, `extends`, `import`, `super`, and in strict mode `let`, `static`, `yield`, …) are lexed as identifiers. Rejecting them is the parser's job, because it depends on strict mode.
- Keywords are case-sensitive: `Var` is an identifier.

### Numbers

Value is stored as `f64`.

| Form | Examples |
|---|---|
| Integer | `0`, `42` |
| Decimal | `2.75`, `.5`, `1.` |
| Exponent | `1e3`, `1.5E-2`, `2e+2`, `1.e2` |
| Hex | `0xff`, `0XFF` |

- Decimal values are parsed by Rust's `f64` parser, which rounds correctly. Too-large values become `Infinity` (`1e400`).
- Hex values up to 32 digits are exact before the final rounding to `f64`.
- `1..toString` lexes as `1.`, `.`, `toString`.

### Strings

Single or double quotes. The token holds the **decoded** value, without quotes.

| Escape | Meaning |
|---|---|
| `\n \t \r \b \f \v` | Control characters |
| `\' \" \\` | The character itself |
| `\0` (not followed by a digit) | NUL |
| `\xHH` | Two hex digits |
| `\uHHHH` | Four hex digits; a high surrogate followed by `\uDC00`–`\uDFFF` joins into one character |
| `\` + line terminator | Line continuation: produces nothing |
| `\` + any other character | That character (`\q` → `q`) |

### Punctuators

All 48 ES5 punctuators, matched **longest first**: `a+++b` is `a ++ + b`, `>>>=` is one token.

### Comments and whitespace

- `// …` to end of line, and `/* … */`. Neither produces a token.
- Whitespace: tab, vertical tab, form feed, space, no-break space (U+00A0), byte-order mark (U+FEFF) and other Unicode space separators. U+0085 (next line) is **not** whitespace in JavaScript and is an error.
- Line terminators: `\n`, `\r`, `\r\n`, U+2028, U+2029.

## `newline_before`

Each token records whether a line terminator came between it and the previous token, including one inside a `/* */` comment. The parser uses it for automatic semicolon insertion and restricted productions:

```js
return
x;      // parsed as `return; x;` because `x` has newline_before = true
```

## Errors

Lexing stops at the first error. Each error has a span the CLI underlines.

| `LexErrorKind` | Raised by | Span covers |
|---|---|---|
| `UnexpectedChar(c)` | A character that starts no token: `#`, `@`, `` ` ``, `\`, U+0085 | The character |
| `UnterminatedString` | No closing quote before a line break or end of input | Opening quote to the break |
| `UnterminatedComment` | `/*` with no `*/` | The `/*` |
| `InvalidEscape` | `\x4`, `\u12`, `\8`, `\9` | The escape |
| `LoneSurrogate` | `\uD83D` alone, or a lone low surrogate | The escape |
| `LegacyOctal` | `010`, `08`, `"\1"`, `"\01"` | The literal or escape |
| `InvalidNumber` | `0x`, `1e`, `1e+`, `3in`, `1_000` | The literal plus the bad character |

## Known limits

| Limit | Why | Where it gets handled |
|---|---|---|
| No regular expression literals: `/` is always division | Whether `/` starts a regex depends on grammar context the lexer does not have | The parser will re-scan from a `/` when it expects an expression |
| No `\u` escapes in identifiers (`abc`) | Rare in real code | Lexer, later |
| Legacy octal (`010`, `"\1"`) is rejected, not converted | It is invalid in strict mode and almost never intended | Kept as an error |
| Lone surrogates in strings are rejected | Rust `String` cannot hold them; JavaScript strings are UTF-16 | The engine's own string type |
| Identifier characters use Rust's `is_alphabetic` / `is_alphanumeric` | Close to, but not exactly, Unicode ID_Start / ID_Continue; some combining marks differ | Exact tables later, if test262 needs them |
| Template literals (`` ` ``) | ES2015 | ES2015 phase |

## Files

| File | Holds |
|---|---|
| `src/lib.rs` | Crate docs, public exports |
| `src/lexer.rs` | `Lexer`, `tokenize`, character classes, tests |
| `src/token.rs` | `Token`, `TokenKind`, `Keyword`, `Punct` |
| `src/span.rs` | `Span` |
| `src/line_index.rs` | `LineIndex`, `LineCol` |
| `src/error.rs` | `LexError`, `LexErrorKind` |

## Tests

`cargo test -p rusted_lexer` runs the unit tests: every token kind, every escape, every error kind with its span, longest-match punctuators, `newline_before` in all its cases, Unicode identifiers and whitespace, and byte-accurate spans.
