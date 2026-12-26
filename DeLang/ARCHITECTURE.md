# DeLang Architecture

## Design principle

The compiler must remain deterministic and usable without an LLM. AI is an optional development assistant, not a trusted compiler stage and not a runtime requirement.

## Intended pipeline

1. Source loading: read `.dela` files and preserve source locations.
2. Lexer: convert characters into tokens.
3. Parser: convert tokens into an abstract syntax tree (AST).
4. Semantic analysis: validate names, types, scopes, and language rules.
5. Intermediate representation (IR): represent validated program meaning independently of output syntax.
6. Code generation: lower supported IR constructs into Rust source or a later backend.
7. Build integration: invoke Cargo/rustc with controlled arguments and report diagnostics.
8. Testing: compare program behaviour against language-level expectations.

## AI assistance boundary

The optional intelligence layer may explain errors, suggest edits, help clarify ambiguous requirements, and propose code. It must not silently rewrite source or bypass parser/type-checker/compiler validation. Generated changes should be reviewable by the developer.

## Execution modes

- Script mode: compile or run a `.dela` file.
- Interactive mode: accept one or more REPL entries and evaluate/compile them using the same language semantics as scripts.

## Initial implementation

The current workspace is scaffolding. The CLI's initial `check` command only verifies that a source file can be read and has the `.dela` extension. The lexer, parser, semantic analysis, IR and code generator are placeholders for future implementation.
