# ADR-0001: Rust core, TypeScript workbench, two package managers

## Status

Accepted

## Context

The product parses and transforms very large legacy codebases (COBOL copybooks, Java 8 sources, AngularJS trees, .NET Framework solutions). Workloads are CPU-bound, long-running, and must be reproducible for audit. The UI is a code-workbench-style application that needs fast rendering of diffs, dependency graphs, and migration plans.

Constraints: a small agent org, a monorepo, CI that must stay under ten minutes, and a hard requirement that migration results be deterministic — the same input must produce the same output, byte for byte, so customers can audit a migration.

## Decision

Rust for the engine crates (`parsers`, `transform`, `verify`, `engine`) because parsing and code generation are CPU-bound and need predictable memory use and deterministic output. TypeScript for `apps/workbench` because the UI layer changes fastest and benefits from the ecosystem. One monorepo, two package managers: Cargo for the crates, pnpm for the app.

## Alternatives considered

| Option | Why rejected |
|---|---|
| TypeScript everywhere | Parser performance and memory ceiling on multi-million-line codebases; GC pauses during large analyses |
| Go core | Fine performance, but weaker for parser combinators and zero-cost abstractions; smaller ecosystem for compiler work |
| Java/Kotlin core | JVM startup and memory overhead for CLI-style analysis jobs; deployment footprint |
| Separate repos | Version skew between engine and workbench during rapid iteration |

## Consequences

- Positive: fast, deterministic core; one repo, one CI pipeline; clear boundary between engine and UI.
- Negative: two toolchains to maintain; contributors need both Rust and Node installed.
- Follow-ups: benchmark harness ticket for the parser (Phase 1); WASM build of `verify` for in-browser diffing (Phase 2, only if the UI needs it).
