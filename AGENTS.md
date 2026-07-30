# Repository Agent Guide

## Project map

- `crates/agentic-kit-cli/` — Rust CLI and control-layer implementation
- `.agentic/` — canonical project/policy specifications and generated lock
- `schemas/` — versioned public JSON Schemas
- `compatibility/` — tested vendor/dialect registry
- `packs/` — optional domain packs only
- `evals/` and `fixtures/` — executable evaluation corpus
- `docs/` — architecture, decisions, plans, and runbooks

## Commands

- Format: `cargo fmt --all -- --check`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Test: `cargo test --all-targets`
- Validate: `cargo run -- validate`
- Doctor: `cargo run -- doctor`
- Verify: `cargo run -- verify --profile handoff`
- Render check: `cargo run -- render --check`

Do not invent commands; `.agentic/project.yaml` is the canonical verification contract.

## Invariants

- Default process execution uses structured `argv`, never shell parsing.
- Required checks cannot be skipped.
- Generated files are owned through `.agentic/lock.json`; never overwrite drift.
- Unsupported capability mappings fail closed.
- Stable and experimental adapter dialects remain separate.
- No generic agent, reviewer, workflow skill, worktree manager, or sandbox implementation.
- Never read secrets or perform external writes without explicit authorization.

## Definition of done

Review the complete diff, run targeted checks and the handoff profile, run
`git diff --check`, and report assumptions, unverified items, residual risk, and rollback.
