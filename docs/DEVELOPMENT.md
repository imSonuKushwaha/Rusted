# Development

## Setup

1. Install Rust with [rustup](https://rustup.rs). The minimum version is 1.85 (edition 2024).
2. Clone the repo and build: `cargo build`.
3. Optional, for the code graph used by Claude Code: run `/rusted-knowledge-graph-setup` in a Claude Code session at the repo root.

## Everyday commands

```bash
cargo build                                  # debug build
cargo build --release                        # optimised build (LTO, one codegen unit)
cargo test --workspace                       # all tests, all crates
cargo test -p rusted_lexer                   # one crate
cargo clippy --workspace --all-targets       # lint
cargo fmt --all                              # format
cargo doc --no-deps --open                   # API docs
cargo run -- --tokens examples/hello.js      # run the CLI
```

## Before pushing

CI runs these on Linux, macOS and Windows with warnings as errors. Run them locally first:

```bash
cargo fmt --all --check
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets
RUSTFLAGS="-D warnings" cargo test --workspace
```

CI is defined in `.github/workflows/ci.yml` and runs on every push to `main` and on every pull request.

## Repository layout

```
Cargo.toml              workspace: members, shared metadata, lints, release profile
crates/<name>/          one crate per pipeline stage
docs/                   project documentation (this folder)
examples/               sample JavaScript files
.github/workflows/      CI
.claude/skills/         Claude Code skills: the knowledge graph and its setup
.mcp.json               registers the code-review-graph server for Claude Code
CLAUDE.md               working rules for Claude Code sessions
```

## Adding a crate

1. Create `crates/rusted_<name>/` with `Cargo.toml` and `src/lib.rs`. Any folder under `crates/` is a workspace member automatically.
2. In its `Cargo.toml`, inherit the shared fields and lints:

   ```toml
   [package]
   name = "rusted_<name>"
   description = "…"
   version.workspace = true
   edition.workspace = true
   license.workspace = true
   repository.workspace = true
   rust-version.workspace = true

   [lints]
   workspace = true
   ```

3. Add it to `[workspace.dependencies]` in the root `Cargo.toml` so other crates can write `rusted_<name>.workspace = true`.
4. Start `lib.rs` with crate docs and `#![forbid(unsafe_code)]` (every crate except `rusted_gc`).
5. Follow the dependency rules in [ARCHITECTURE.md](ARCHITECTURE.md#dependency-rules).
6. Write `docs/<name>.md`, add a row to the crate table in `ARCHITECTURE.md`, and add the matching knowledge file (see below).

## Code conventions

- **Comments describe the code**: what it is, what it does, what a caller must know. No history, no "fixed bug X", no dates.
- **Public items have doc comments.** `cargo doc` should read as a manual.
- **Errors carry a `Span`.** Never report an error without a location.
- **Tests sit beside the code** in `#[cfg(test)] mod tests`. Every error kind gets a test that checks its span.
- **No `unwrap()` on input-dependent paths.** `expect("reason")` only where the invariant is guaranteed by the code around it.
- **No new dependencies without a reason** written in the pull request.

## Documentation and the knowledge graph

`docs/` is the source of truth. `.claude/skills/rusted-knowledge-graph/knowledge/` holds short summaries for Claude Code, and `knowledge/sources.json` maps each doc to the summary that follows it.

- A change that edits a doc updates the mapped knowledge file in the same commit.
- A code-only change leaves the knowledge alone.
- A new doc is added to `sources.json` and summarised in a knowledge file listed in `knowledge/INDEX.md`.

## Secrets

`.env` holds `GITHUB_TOKEN` and is git-ignored. `.env.example` shows the expected keys. Never commit `.env`.
