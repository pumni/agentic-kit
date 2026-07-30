---
name: database-migration
description: Design and validate a backward-compatible database migration.
---

# Database migration

Use expand-contract sequencing. State the compatibility window, backfill
strategy, rollback limitations, lock/runtime risk, and old/new application
version interoperability. Verify schema, data, and deployment order separately.
Never claim rollback is safe when the migration destroys or rewrites data.
