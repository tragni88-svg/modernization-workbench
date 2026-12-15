# Rooms and ownership

The company runs in Cue. This file is the bridge between the org chart and the code: which room owns which paths, and which agent is accountable.

| Room | Lead | Owns in this repo |
|---|---|---|
| Board Room | You | Roadmap, releases, spend, pricing |
| Exec Room | Atlas | `ROOMS.md`, ticket hygiene, weekly plan |
| Product Room | Compass | `specs/`, roadmap docs |
| Design Room | Lens | `apps/workbench/src/components`, design tokens |
| Architecture Room | Blueprint | `docs/adr/`, interface contracts |
| Squad Anvil | Anvil | `crates/engine` |
| Squad Loom | Loom | `apps/workbench` (editor shell) |
| Squad Kiln | Kiln | `crates/engine` AI hooks, `crates/verify` eval suites |
| Squad Quill | Quill | auth, billing, accounts (Phase 4) |
| Squad Relic | Relic | `crates/parsers`, `crates/transform` (the revenue wedge) |
| QA & Release Room | Shield | CI config, test thresholds, release notes |
| DevRel Room | Beacon | `docs/`, samples, changelog |
| Revenue & Support Room | Prospector | pilot briefs, customer-facing docs |

## Handoffs that touch this repo

- **Spec → tickets:** Scribe writes the PRD in `specs/`; the squad lead breaks it into tickets.
- **Code → merge:** engineer opens the PR; the squad's review engineer reviews; CI must be green.
- **Merge → release:** Gatekeeper tags the release; Canary rolls it out; Watchtower watches the dashboards.
- **Release → docs:** Beacon updates `docs/`; Courier writes the changelog entry.

## The 20 Cue identities (everything else is a worker)

Atlas, Compass, Forge, Shield, Pathfinder, Scribe, Prospector, Closer, Pilot, Guide, Haven, Triage, Remedy, Beacon, Herald, Harbor, Billing, Counsel, Gatekeeper, Sentry.
