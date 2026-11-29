# Rusted — knowledge index

Load this first. It is the map; each area file below holds the detail for one part of the engine. The source files and `docs/` are the truth — this is a distillation that points at them.

## What Rusted is

A small, memory-efficient JavaScript engine in Rust. Priorities, in order: low RAM, fast startup, safe embedding (memory and time limits), correctness (test262), then speed. No JIT: bytecode interpreter, compact objects, tight GC. Language target: ES5 subset first, then ES2015+.

## Pipeline

```
source → rusted_lexer → tokens → rusted_parser → AST (rusted_ast)
       → rusted_compiler → bytecode (rusted_bytecode)
       → rusted_vm (+ rusted_gc, rusted_builtins) → result
rusted_engine wraps all of it; rusted_cli and bindings/ sit on rusted_engine.
```

| Crate | State |
|---|---|
| `rusted_lexer` | done — `lexer.md` |
| `rusted_cli` | `--tokens` only — `cli.md` |
| `rusted_ast`, `rusted_parser` | next |
| `rusted_bytecode`, `rusted_compiler`, `rusted_gc`, `rusted_vm`, `rusted_builtins`, `rusted_engine` | planned |
| `bindings/node` (napi-rs), `bindings/wasm`, `bindings/c` | planned |

## Dependency rules

- Dependencies point down the pipeline only.
- `rusted_ast` is data only.
- Outside code (CLI, bindings) uses `rusted_engine` only, once it exists.
- `#![forbid(unsafe_code)]` everywhere except `rusted_gc`.
- New third-party dependency needs a stated reason.

## Repo map

| Path | Holds |
|---|---|
| `Cargo.toml` | Workspace: members `crates/*`, shared package fields, lints, release profile (LTO) |
| `crates/rusted_lexer/` | Lexer |
| `crates/rusted_cli/` | `rusted` binary |
| `docs/` | `ARCHITECTURE.md`, `lexer.md`, `cli.md`, `DEVELOPMENT.md` |
| `examples/` | Sample JS |
| `.github/workflows/ci.yml` | fmt, clippy, test on Linux/macOS/Windows, warnings as errors |
| `.env` | `GITHUB_TOKEN`, git-ignored — never print or commit |

## Commands

```bash
cargo test --workspace
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets
cargo fmt --all --check
cargo run -- --tokens examples/hello.js
```

## Conventions (from DEVELOPMENT.md)

- Public items have doc comments; comments describe the code, never its history.
- Every error carries a `Span`; every error kind has a test checking its span.
- Tests beside the code in `#[cfg(test)] mod tests`.
- No `unwrap()` on input-dependent paths.
- Adding a crate: `crates/rusted_<name>/`, inherit `workspace = true` fields and lints, add to `[workspace.dependencies]`, write `docs/<name>.md`, add a knowledge file here.

## Area files

| File | Covers |
|---|---|
| `lexer.md` | Token kinds, numbers, strings and escapes, punctuators, `newline_before`, error kinds and spans, known limits |
| `cli.md` | Commands, exit codes, `--tokens` output, error rendering |

`sources.json` maps each doc to the knowledge file that summarises it; when a doc changes, its knowledge file is updated in the same commit (see `CLAUDE.md`).

## Working rules

- The graph finds code; **open the file before editing it or stating what it does.**
- Answer questions in chat; edit only on instruction.
- Commit and push only when the user says so.
