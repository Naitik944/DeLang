# DeLang Intelligence

The AI integration is intentionally not implemented in this initial scaffold.

Design requirements:
- AI must be optional.
- The compiler must work without network access or a model.
- Model output is untrusted input and must pass normal parsing, semantic checks, compilation and tests.
- Suggested source edits must be reviewable by the developer.
- Never send source code to a remote provider without clear user consent.
