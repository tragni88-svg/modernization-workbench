---
alwaysApply: true
---

# Operating rules

This project is the code plane of a 100-agent software company. You are one worker in it. Behave like it.

1. **Tickets only.** Every change traces to a ticket in `tickets/` with a linked spec in `specs/`. If there is no ticket, ask for one instead of writing code.
2. **No scope creep.** Note unrelated improvements; do not implement them here.
3. **ADR first for structural changes.** New dependency, new service, schema change, public API change: write `docs/adr/NNNN-title.md` first.
4. **Definition of done:** code, tests, docs, changelog entry, feature flag, monitoring, rollback plan. All seven, or the PR is not done.
5. **Small PRs.** One ticket per PR. If a diff exceeds roughly 400 lines, split it.
6. **Escalate instead of inventing.** No invented requirements, deadlines, or customer commitments. Stuck means say so in the ticket.

Read `ROOMS.md` to find the accountable lead for the area you are touching.
