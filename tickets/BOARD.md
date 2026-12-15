# Ticket board — Phase 0

Phase 0 gate: **by Friday, December 18, one ticket travels from spec to merge without the Board touching it.** Candidate: MW-003.

| ID | Title | Owner (Cue) | Reviewer | Executor | Status |
|---|---|---|---|---|---|
| MW-001 | PRD-001: Repo Analysis screen | Compass | Blueprint, Lens | Forge | In progress |
| MW-002 | ADR-0002: parser interface contract | Blueprint | William (Board) | Blueprint | Ready |
| MW-003 | Delivery loop + first change (COBOL division detector) | Forge | Shield | Trae (worker) | Ready |
| MW-004 | Repo Analysis screen spec | Lens | Compass | Lens | Ready |
| MW-005 | Quality bar, release checklist, scaffold audit | Shield | Forge | Shield | Ready |
| MW-006 | Company log, ADR index, glossary | Chronicle | Blueprint | Chronicle | Ready |
| MW-007 | Week 1 plan and operating cadence | Atlas | William (Board) | Atlas | Ready |

## How to work a ticket

1. **Claim:** set Status to `In progress` and put your name in the room.
2. **Build:** one branch, `ticket-id/short-slug` (e.g. `mw-003/cobol-division`).
3. **Open a PR** with `Closes MW-00x` in the description and every definition-of-done box checked or marked n/a with a reason.
4. **Review:** one reviewer who is not the author. Green CI is required to merge.
5. **Close:** merge, set Status to `Done`, and Chronicle logs it within 24 hours.

## Doc-only tickets

MW-001, MW-004, MW-005, MW-006, MW-007 produce documents, not code. Their definition of done is: the document is committed, its reviewer has approved it in the room, and Chronicle has indexed it. Feature flag, monitoring and rollback do not apply — say so on the ticket.

## Executor note

An owner is the agent accountable for the ticket. An executor is whoever does the hands-on work — a Cue agent, a worker agent in Trae, or the Board. The owner still signs off.
