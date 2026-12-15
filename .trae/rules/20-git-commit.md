---
scene: git_message
---

# Commit messages

Use Conventional Commits: `<type>(<scope>): <summary>`

Types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `perf`, `ci`.

Scopes: `engine`, `parsers`, `transform`, `verify`, `workbench`, `ci`, `docs`.

Rules:

- Summary in the imperative mood, lowercase, no trailing period, under 72 characters.
- Reference the ticket in the body: `Refs: MW-123`.
- Breaking changes get a `!` after the scope and a `BREAKING CHANGE:` footer.

Examples:

```
feat(parsers): add COBOL division parser
fix(engine): handle empty migration plan
docs(adr): record the stack decision
```
