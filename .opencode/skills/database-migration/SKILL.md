---
name: database-migration
description: Design and validate backward-compatible database migrations
---

# Workflow

1. Read `docs/development/migrations.md`.
2. Identify supported deployment order and compatibility window.
3. Prefer expand-and-contract.
4. Separate schema expansion, backfill and contract steps when needed.
5. Define idempotency, batching, observability and failure recovery.
6. Validate old and new application versions when rolling deployment is possible.
7. Document rollback limitations.
8. Never execute production migration from a normal coding session.
