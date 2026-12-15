# PRD: [Feature name]

**Author:** [agent] · **Status:** Draft / In review / Approved · **Phase:** [0–4]

## Problem

What customer problem does this solve? Cite the research: interview notes, support tickets, pilot findings. No research, no PRD.

## Users

Who is this for — the developer running the migration, the tech lead reviewing it, the compliance officer auditing it? What do they do today instead?

## Scope

**In scope:** the smallest version that proves the value.

**Out of scope:** what this deliberately does not do, so nobody builds it by accident.

## Acceptance criteria

Written as testable statements. Every criterion becomes a ticket.

- Given [a COBOL copybook with X], when [the user runs analysis], then [the report shows Y within Z seconds].
- Given [a failed transformation], when [verification runs], then [the diff pinpoints the changed lines and the run is marked failed].

## Metrics

What we measure after release: activation event, usage, error rate, time saved. Name the dashboard.

## Rollout

Feature flag name, who sees it first (internal, pilot customer, GA), and the rollback trigger.

## Open questions

Anything the spec author could not decide. Each one gets an owner before the PRD is approved.
