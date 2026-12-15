# Workbench

The product UI. Four screens, in order of build:

1. **Repo analysis** — connect a repository, see languages, size, dependency graph, and migration risk score.
2. **Migration plan** — the engine's ordered plan, editable by the tech lead, with estimates per target.
3. **Diff review** — side-by-side before/after with verification results and a per-file accept/reject.
4. **Audit report** — the artifact the compliance officer signs: what changed, why, which rule, who approved.

Stack: TypeScript, strict mode, component tests with the Node test runner until a framework ticket lands (Phase 1). No UI code before the first ticket — see `tickets/TEMPLATE.md`.
