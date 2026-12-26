# DeLang

**An AI-assisted, Rust-powered programming language.**

DeLang is an experimental general-purpose programming language designed around `.dela` source files. Its long-term goal is to combine an approachable development experience, optional LLM-assisted programming support, and native executable generation through a Rust-based compiler toolchain.

> **Project status: early development.** The repository is a foundation and prototype, not a production-ready language. Features described in the roadmap are planned unless implemented and documented.

## Initial goals

- `.dela` source files.
- Interactive REPL and script execution.
- A compiler core implemented in Rust.
- A clear language specification and useful diagnostics.
- Rust code generation and native compilation.
- Optional open-source LLM assistance.
- VS Code support and developer tooling.

## Build

Requirements: a recent stable Rust toolchain and Cargo.

```bash
cargo build --workspace
cargo test --workspace
```

## Run the prototype CLI

```bash
cargo run -p delang -- --help
cargo run -p delang -- check examples/hello.dela
```

The initial `check` command is only a prototype source-file check. It does not yet provide full parsing, type checking, AI reasoning, or Rust compilation.

## Project layout

- `crates/delang-cli`: command-line interface.
- `crates/delang-compiler`: compiler library and its front-end modules.
- `examples`: sample `.dela` programs.
- `docs`: design notes and future technical documentation.
- `tests`: integration-test location.

## Documentation

- [Language specification](LANGUAGE_SPEC.md)
- [Architecture](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## License

DeLang is licensed under Apache-2.0. See [LICENSE](LICENSE).
