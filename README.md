# Modernization Workbench

Monorepo for the AI-native legacy modernization platform: repo analysis, transformation, verification, and audit reporting for COBOL, Java 8, AngularJS, and .NET Framework codebases.

This repo is the **code plane**. The **control plane** — the 100-agent org, rooms, tickets, releases — lives in Cue and Manus Automations (see `ROOMS.md`). Any IDE can edit this repo; the rules in `.trae/rules/` and `AGENTS.md` keep every agent, in Trae or elsewhere, on the same discipline.

## Status

Phase 0 scaffold. The engine crates compile and the test suites pass; no product code yet.

## Layout

```
crates/
  engine/     core orchestration: analysis jobs, migration plans, job state
  parsers/    language front ends: COBOL, Java, TypeScript/AngularJS, C#
  transform/  transformation rules and code generation
  verify/     equivalence checks, diff review, test generation
apps/
  workbench/  the product UI (TypeScript)
docs/adr/     architecture decision records — every structural change gets one
specs/        PRDs with acceptance criteria
tickets/      ticket template (the unit of work)
.trae/rules/  project rules for Trae's agent
```

## Quickstart

```bash
cargo test          # engine, parsers, transform, verify
pnpm install
pnpm -r test        # workbench
```

## The rules that matter

1. **Every change starts as a ticket** (`tickets/TEMPLATE.md`) linked to a spec.
2. **Every structural change gets an ADR** (`docs/adr/0000-template.md`).
3. **Definition of done:** code, tests at threshold, docs, changelog entry, feature flag, monitoring, rollback plan.
4. **No agent adds scope.** New scope is a new ticket, scored by Compass.

## Stack

Rust for the engine (parsers, transforms, verification), TypeScript for the workbench. Rationale in `docs/adr/0001-stack.md`.
