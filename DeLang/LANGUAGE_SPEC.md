# DeLang Language Specification (Draft 0.1)

This document is an initial design draft. It is not yet a stable or complete language specification.

## Source files

- File extension: `.dela`
- Text encoding: UTF-8
- Newlines: LF or CRLF

## Initial syntax direction

The first prototype aims to support familiar, explicit constructs:

```text
let name = "DeLang"
let count = 3

print("Hello from " + name)
print(count)
```

Planned constructs include:

- immutable and mutable variable declarations;
- integer, decimal, boolean and string values;
- arithmetic and comparison expressions;
- function declarations and calls;
- `if` / `else`;
- loops;
- collections;
- explicit error handling.

## Types

The intended direction is static typing with type inference where it is unambiguous. Exact type names, coercion rules, mutability rules and inference constraints are not finalized.

## AI-assisted authoring

Natural-language instructions may be supported as an optional, explicitly marked language feature or editor workflow. They must not make ordinary source parsing unpredictable. The exact syntax and semantics are undecided.

## Compatibility

Breaking syntax or semantic changes may occur before a 1.0 release. Do not rely on this draft as a stable language contract.
