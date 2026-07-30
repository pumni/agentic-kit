# Dependency Rules

## Allowed direction

```text
transport/UI
→ application
→ domain

infrastructure
→ application/domain interfaces
```

## Forbidden examples

- Domain importing HTTP framework.
- Service importing concrete database client.
- UI reaching persistence directly.
- Shared utility importing a feature package.
- Circular package dependency.

## Enforcement

Replace the placeholder implementation in `scripts/check-architecture` with:

- dependency-cruiser;
- ArchUnit;
- import-linter;
- custom AST check;
- workspace boundary rule;
- another project-specific tool.

Error messages should include a remediation path, not only “rule failed”.
