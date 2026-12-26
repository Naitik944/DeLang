# Contributing to DeLang

Thanks for your interest in DeLang. The project is experimental and welcomes focused discussions and contributions.

## Before starting

1. Read `README.md`, `ARCHITECTURE.md`, and `LANGUAGE_SPEC.md`.
2. Check existing issues before starting a large change.
3. For language syntax or semantic changes, open an issue or discussion first.

## Development setup

Install a stable Rust toolchain, then run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Pull requests

- Keep changes focused.
- Add or update tests for behaviour changes.
- Update documentation when syntax or semantics change.
- Explain design trade-offs in the pull request.
- Do not claim a feature is implemented unless it works and is tested.

## AI-generated contributions

AI tools may be used, but contributors are responsible for understanding, testing, licensing and reviewing submitted code.
