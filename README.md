# Rusted

A small, memory-efficient JavaScript engine written in Rust.

Rusted is built for low RAM, fast startup and safe embedding rather than peak speed. It uses an interpreter instead of a JIT, compact object layout and a tight garbage collector. The first target is an ES5 subset, followed by ES2015+.

## Status

**Phase 1: front end.** The lexer is done: `rusted --tokens file.js` prints the token stream.

## Architecture

The engine is a Cargo workspace of small crates. Each crate has one job, and outside code talks only to `rusted_engine`, so internals can change without breaking users.

```
source text
    │
    ▼
rusted_lexer      text → tokens                    ✅ done
    │
    ▼
rusted_parser     tokens → AST (rusted_ast)        ⏳ next
    │
    ▼
rusted_compiler   AST → bytecode (rusted_bytecode)
    │
    ▼
rusted_vm         runs bytecode, uses rusted_gc and rusted_builtins
    │
    ▼
rusted_engine     public API: Engine, eval, memory and time limits
    │
    ├── rusted_cli        `rusted` command
    └── bindings/         node (napi-rs), wasm, c
```

## Roadmap

1. **Front end**: lexer → AST → parser for an ES5 subset (variables, functions, control flow, objects, arrays, closures).
2. **Tree-walking interpreter**: run programs end to end.
3. **Bytecode compiler + VM**: replace the tree-walking interpreter.
4. **Garbage collector + memory limits**.
5. **Built-ins + test262 runner**: `Object`, `Array`, `String`, `Math`, `JSON`; track conformance as a pass rate.
6. **Node.js binding (napi-rs)**: publish a sandbox package to npm.
7. **ES2015+**: `let`/`const`, classes, arrow functions, promises, async.
8. **WASM and C bindings**.

## Build and run

Requires Rust 1.85+ (install via [rustup](https://rustup.rs)).

```bash
cargo build
cargo run -- --tokens examples/hello.js   # print tokens
cargo test --workspace                    # run all tests
```

Example output:

```
   2:1   Keyword function
   2:10  Identifier add
   2:13  Punct (
```

Errors point at the exact location:

```
error: unterminated string literal
 --> bad.js:2:9
  |
2 | var s = "abc
  |         ^^^^
```

## Project layout

```
crates/
  rusted_lexer/   tokens, spans, line/column lookup
  rusted_cli/     the `rusted` binary
examples/         sample JavaScript files
```

## Measuring memory (macOS)

```bash
cargo build --release
/usr/bin/time -l ./target/release/rusted --tokens examples/hello.js
```

Look at `maximum resident set size`.

## License

[GNU Affero General Public License v3.0](LICENSE).
