# Testing Strategy

## Layers

| Layer | Purpose | Command |
|---|---|---|
| Unit | Pure logic and local contracts | `cargo test --lib` |
| Contract | Schema and adapter compatibility | `cargo test --all-targets` |
| Integration | CLI, runner, migration, and evidence | `cargo test --all-targets` |
| End-to-end | Canonical handoff profile | `cargo run -- verify --profile handoff` |

## Bug fixes

Prefer:

```text
reproduce → regression test fails → fix → regression passes → surrounding suite
```

## Test quality

A test must prove behaviour, not implementation shape alone.

Avoid:

- assertions that cannot fail meaningfully;
- mocks that bypass the code under test;
- deleting assertions to make a patch pass;
- snapshot churn without behavioural review;
- relying only on happy paths for authorization or data integrity.
