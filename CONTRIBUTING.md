# Contributing to Modernization Workbench

Thank you for contributing! This project follows a strict agentic workflow to ensure auditability and quality.

## Operating Rules

1.  **Tickets Only**: Every change must trace to a ticket in `tickets/`.
2.  **Branch Naming**: Use the format `ticket-id/short-slug` (e.g., `mw-003/cobol-division`).
3.  **No Direct Pushes**: Never push directly to `main`. All changes must go through a Pull Request.
4.  **Review Process**: Every PR requires at least one reviewer who is not the author.
5.  **Continuous Integration**: All CI jobs must pass before merging.
    - **Rust**: `cargo fmt`, `cargo clippy`, `cargo test`.
    - **Node**: `pnpm -r test`.
6.  **Definition of Done**: Follow the checklist provided in the PR template.

## Agent Guidelines

If you are an AI agent working in this repository, please refer to [AGENTS.md](AGENTS.md) for the full operating contract and technical rules.

## Getting Started

1.  Claim a ticket from the board.
2.  Create a branch following the naming convention.
3.  Implement changes following the [code style rules](.trae/rules/10-code-style.md).
4.  Verify your changes locally using the Rust and Node toolchains.
5.  Open a PR and assign the reviewer named in the ticket.
