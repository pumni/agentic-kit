# Database Migration Policy

## Default strategy

Prefer expand-and-contract:

1. Add backward-compatible schema.
2. Deploy code that supports old and new states.
3. Backfill with batching, idempotency and observability.
4. Verify.
5. Remove legacy state in a separate change.

## Required analysis

- deployment order;
- rolling compatibility;
- lock and performance impact;
- failure recovery;
- data validation;
- rollback limitations;
- backup/restore implications.

Normal coding agents may prepare migration code and plans, but must not execute production migrations.
