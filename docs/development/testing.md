# Testing Strategy

## Layers

| Layer | Purpose | Command |
|---|---|---|
| Unit | Pure logic and local contracts | Configure in `scripts/project-commands.conf` |
| Contract | Boundary compatibility | Configure |
| Integration | Components and real adapters | Configure |
| End-to-end | User-visible flow | Configure |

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
