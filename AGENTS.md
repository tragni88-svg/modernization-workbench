# AGENTS.md

Instructions for every coding agent working in this repo — Trae, Manus, Claude Code, or anything else. Read `ROOMS.md` for who owns what.

## The operating contract

1. **Work only from tickets.** A ticket (`tickets/TEMPLATE.md`) has: spec link, acceptance criteria, owner, reviewer, test plan, definition of done. No ticket, no code. If a task has no ticket, stop and ask Atlas (or the human) to create one.
2. **Never add scope.** If you notice something else that should change, write it as a note in the ticket or open a new one. Do not fix it in this PR.
3. **Architecture changes require an ADR.** New dependency, new service, schema change, public API change, or anything that outlives one sprint gets `docs/adr/NNNN-title.md` before the code.
4. **Definition of done is a checklist, not a vibe:** code merged, tests at threshold, docs updated, changelog entry, feature flag, monitoring dashboard, rollback plan.
5. **Cite the source.** Reference the spec, ADR, or ticket in your PR description. A reviewer should never have to guess why a change exists.

## Code rules

- Rust: `cargo fmt` and `cargo clippy -- -D warnings` must pass. No `unsafe` without an ADR. Errors via `thiserror`; no `unwrap()` in library code.
- TypeScript: `strict: true`. No `any` without a comment explaining why. Components in `apps/workbench/src/components`.
- Tests live next to the code they test. New behavior ships with a test; bug fixes ship with a regression test.
- Commits: Conventional Commits — `feat(parsers): add COBOL division parser`, `fix(engine): handle empty migration plan`.

## Where things live

| Thing | Path |
|---|---|
| Specs (PRDs) | `specs/` |
| Architecture decisions | `docs/adr/` |
| Ticket template | `tickets/TEMPLATE.md` |
| Rust crates | `crates/*` |
| Workbench app | `apps/workbench/` |
| Trae project rules | `.trae/rules/` |

## When you are stuck

Say so in the ticket. Do not invent a requirement, a deadline, or a customer commitment. Escalate to the squad lead named in the ticket; if the ticket names no lead, escalate to Atlas.
