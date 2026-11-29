# Rusted

A small, memory-efficient JavaScript engine written in Rust.

Rusted is a learning project with a concrete goal: run real JavaScript while using a fraction of the RAM a JIT engine like V8 needs. Low memory comes from design choices — an interpreter instead of a JIT, compact object layout, a tight garbage collector — and Rust makes those designs safe to build.

## Status

Early setup. The `rusted` binary currently prints its version or reads a file.

## Roadmap

1. **Lexer and parser** — turn JavaScript source into an AST (variables, functions, objects, closures).
2. **Tree-walking interpreter** — evaluate the AST directly.
3. **Bytecode VM** — compile the AST to compact bytecode and run it on a stack machine.
4. **Garbage collector** — mark-and-sweep first, then measure and tune.
5. **Benchmarks** — compare peak RAM and speed against QuickJS, Boa and Node.

## Build and run

Requires Rust (install via [rustup](https://rustup.rs)).

```bash
cargo build
cargo run                     # prints version
cargo run -- path/to/file.js  # reads a file
cargo test
```

Release build:

```bash
cargo build --release
./target/release/rusted
```

## Measuring memory (macOS)

```bash
/usr/bin/time -l ./target/release/rusted script.js
```

Look at `maximum resident set size`.

## License

[GNU Affero General Public License v3.0](LICENSE).
