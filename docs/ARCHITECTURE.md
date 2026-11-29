# Architecture

Rusted is a JavaScript engine built as a pipeline of small crates. Source text goes in one end; values and side effects come out the other. Each stage has one job and a typed hand-off to the next.

## Design goals

In priority order:

1. **Low memory.** A short script should run in a few megabytes. This rules out a JIT: a JIT keeps several copies of hot functions (bytecode plus machine code per tier) and profiling data.
2. **Fast startup.** No warm-up phase; the first line runs immediately.
3. **Safe embedding.** A host can cap memory and run time, and untrusted code cannot reach the host except through what the host exposes.
4. **Correctness.** Measured against the official test262 suite.
5. **Speed.** Good interpreter speed (QuickJS is the reference point), never at the cost of 1–3.

Language target: an ES5 subset first (variables, functions, control flow, objects, arrays, closures), then ES2015+.

## Pipeline

```
source text (&str)
    │  rusted_lexer      → Vec<Token> / Lexer::next_token
    ▼
tokens
    │  rusted_parser     → rusted_ast::Program
    ▼
AST
    │  rusted_compiler   → rusted_bytecode::Chunk
    ▼
bytecode
    │  rusted_vm         uses rusted_gc (heap) and rusted_builtins (Object, Array, …)
    ▼
result value / thrown error
```

`rusted_engine` wraps the whole pipeline behind one API (`Engine`, `eval`, limits). The CLI and every language binding sit on top of `rusted_engine`.

## Crates

| Crate | Job | Depends on | State |
|---|---|---|---|
| `rusted_lexer` | Text → tokens. Spans, line/column lookup, lexing errors. | — | Done. See [lexer.md](lexer.md). |
| `rusted_cli` | The `rusted` binary. | `rusted_lexer` (later `rusted_engine` only) | `--tokens` only. See [cli.md](cli.md). |
| `rusted_ast` | AST node types. Data only, no logic. | `rusted_lexer` (for `Span`) | Planned |
| `rusted_parser` | Tokens → AST. Automatic semicolon insertion, regex re-scan, early errors. | `rusted_lexer`, `rusted_ast` | Next |
| `rusted_bytecode` | Instruction set and its encoding. | — | Planned |
| `rusted_compiler` | AST → bytecode. Scope resolution, constant pool. | `rusted_ast`, `rusted_bytecode` | Planned |
| `rusted_gc` | Heap, object handles, mark-and-sweep collector, memory accounting. | — | Planned |
| `rusted_vm` | Runs bytecode: stack, call frames, exceptions. | `rusted_bytecode`, `rusted_gc` | Planned |
| `rusted_builtins` | Standard library: `Object`, `Function`, `Array`, `String`, `Number`, `Boolean`, `Math`, `JSON`, `Error`. | `rusted_vm`, `rusted_gc` | Planned |
| `rusted_engine` | Public API. The only crate outside code may use. | all of the above | Planned |
| `bindings/node` | npm package via napi-rs. | `rusted_engine` | Planned |
| `bindings/wasm` | WebAssembly package via wasm-bindgen. | `rusted_engine` | Planned |
| `bindings/c` | C ABI and header for Python, Go and others. | `rusted_engine` | Planned |

## Dependency rules

- **Dependencies point down the pipeline only.** The lexer knows nothing of the parser; the parser knows nothing of bytecode.
- **`rusted_ast` is data.** It holds node types and spans, no behaviour, so the parser, compiler and future tools (formatter, linter) can share it.
- **Outside code uses `rusted_engine` only.** The CLI moves to `rusted_engine` once it exists; bindings never reach into inner crates. Inner crates can then change freely.
- **No `unsafe` outside `rusted_gc`.** Every other crate declares `#![forbid(unsafe_code)]`. The garbage collector is the one place raw memory handling may be needed, and it is kept small and tested.
- **Third-party dependencies need a reason.** Each one adds binary size and build time; the bar is "hard to write well ourselves".

## Errors and locations

Every stage reports errors with a byte `Span` into the original source. `LineIndex` (in `rusted_lexer`) turns a span into a 1-based line and column, counting characters rather than bytes so positions match an editor. The CLI renders errors with the source line and a caret underline.

## Memory notes

- Spans are two `u32` byte offsets (8 bytes), so a source file is limited to 4 GiB.
- Identifiers are owned `String`s in the lexer. An interner, so each name is stored once, belongs with the parser.
- Numbers are `f64`, as in the language.

## Testing

- Unit tests sit beside the code in each crate (`#[cfg(test)] mod tests`).
- The test262 runner (planned, `tools/test262_runner`) reports a pass rate per feature area.
- Memory is measured with `/usr/bin/time -l` on macOS (maximum resident set size) against QuickJS, Boa and Node on the same scripts.
