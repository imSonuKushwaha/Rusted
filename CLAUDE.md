# Rusted

## Working rules

These rules apply to every session in this repo. Follow them exactly.

### Rule 1: Plan before working

Break the task into concrete components. Print them as a markdown checkbox list. Stop and wait for approval before editing files or running mutating commands.

Each item names a file, function or behaviour. Ambiguity goes as a question beside the list, not instead of it.

The gate does not apply to: an explicit waiver, a read-only answer, or a correction inside an already approved scope.

### Rule 2: Report as you go

One item at a time. As each lands, say in two plain lines what finished and what begins now. Ordinary words, never file or function names.

### Rule 3: Completion report

Re-print the same checklist with completed items ticked. Identical wording. Tick only what was done and verified; an unfinished item stays unticked with a one-line reason. Show added scope as new items.

### Rule 4: Write code, don't script it

Edit files with the editing tools. Do not script a rewrite of source or config files.

Scripting is allowed only for the same mechanical change across many files, or a change derived from data. State the reason in one line first. Reading and inspecting are exempt.

### Rule 5: Comments describe the code

A comment says what the thing is, what it does, and what a reader must know to use it. Nothing else.

Never write what it used to be, what it replaced, the bug it fixes, the review that prompted it, anything from the conversation, or a date or version.

### Rule 6: Answer first, verify a claim

A question is answered in chat. Editing is not an answer — the file changes when you say to change it, once the decision is made.

When an instruction rests on a claim about what the code or a config already contains, check the claim before acting on it. Right, and the work goes ahead. Wrong, and that is said plainly instead. This is for claims that can be checked, not for a preference or a decision, which need no proof.

### Rule 7: Commit and push only when told

Never commit or push on your own initiative. A plan item that mentions committing or pushing is not permission. Finish the work, report it, and wait until the user says to commit or push that change.

## The project

A small, memory-efficient JavaScript engine written in Rust. The design favours low RAM, fast startup and safe embedding over peak speed: a bytecode interpreter instead of a JIT, compact object layout and a tight garbage collector. The first language target is an ES5 subset, then ES2015+.

The code is a Cargo workspace. Each crate has one job, and outside code talks only to `rusted_engine`.

| Crate | Job | State |
|---|---|---|
| `crates/rusted_lexer` | source text → tokens, spans, line/column lookup | done |
| `crates/rusted_cli` | the `rusted` binary | `--tokens` only |
| `rusted_ast`, `rusted_parser` | tokens → AST | next |
| `rusted_compiler`, `rusted_bytecode`, `rusted_vm`, `rusted_gc`, `rusted_builtins` | bytecode, execution, memory | planned |
| `rusted_engine` | public API: `Engine`, `eval`, limits | planned |
| `bindings/` (node, wasm, c) | packages for other languages | planned |

Full docs: `docs/ARCHITECTURE.md`, `docs/lexer.md`, `docs/cli.md`, `docs/DEVELOPMENT.md`.

## Starting a session

- Run `/rusted-knowledge-graph`: it loads the code graph map and the engine knowledge.
- On a new machine or a fresh clone, run `/rusted-knowledge-graph-setup` first.

## Keeping the knowledge in step with the docs

The files in `.claude/skills/rusted-knowledge-graph/knowledge/` summarise the project's docs in `docs/`. `knowledge/sources.json` maps each knowledge file to the docs it summarises.

- **A change that edits one of those docs also updates the mapped knowledge file, in the same commit.** Carry over what the doc now says — added, changed or removed behaviour, errors and limits — in the knowledge file's existing style.
- **A change that edits code but no doc leaves the knowledge alone.** Docs are updated for significant changes; the knowledge follows the docs, not every edit.
- **A new doc** (for example `docs/parser.md` for a new crate) is added to `sources.json` and summarised in a new knowledge file listed in `knowledge/INDEX.md`.
- `/rusted-knowledge-graph` reports any knowledge file whose doc changed after it (BEHIND) and any doc no knowledge file lists (UNMAPPED). Offer to update those when it does.

## Commands

```bash
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets     # CI treats warnings as errors
cargo fmt --all --check
cargo run -- --tokens examples/hello.js
```

CI (`.github/workflows/ci.yml`) runs format, clippy and tests on Linux, macOS and Windows.

## Secrets

`.env` holds `GITHUB_TOKEN` and is git-ignored. Never print it, commit it or copy it into another file.
