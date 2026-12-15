---
alwaysApply: false
globs: crates/**/*.rs, apps/**/*.ts, apps/**/*.tsx
---

# Code style

## Rust

- `cargo fmt` before every commit; `cargo clippy -- -D warnings` must pass.
- No `unsafe` without an ADR. No `unwrap()` or `expect()` in library code — return `Result` with `thiserror` types.
- Public items get doc comments. Modules get a `//!` header explaining their job in one paragraph.
- Tests live in a `#[cfg(test)] mod tests` block next to the code, plus integration tests in `tests/`.

## TypeScript

- `strict: true`. No `any` without a comment explaining why.
- Prefer named exports. Components in `apps/workbench/src/components`, one component per file.
- Async errors are caught and surfaced to the UI; no silent `catch {}`.

## Both

- Name things for what they do, not how they're built (`parse_cobol_division`, not `doParse2`).
- Comments explain why, not what. If the code needs a what-comment, rename something instead.
