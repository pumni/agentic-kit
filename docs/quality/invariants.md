# Quality Invariants

Replace examples with project-specific rules.

## Behaviour

- Public contracts remain backward-compatible unless explicitly versioned.
- Authorization is enforced server-side.
- Duplicate events are idempotent where required.
- Data transitions preserve defined invariants.

## Architecture

- Dependency direction is acyclic.
- Domain does not import infrastructure.
- External input is validated at boundaries.

## Delivery

- Generated files are reproducible.
- Migration order is compatible.
- Verification command is non-interactive and deterministic.
- Secrets never enter Git.

Each invariant should map to a test, linter, hook or explicit review item.
