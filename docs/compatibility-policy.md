# Adapter compatibility and deprecation

`compatibility/registry.json` is the support contract. An entry is:

- `supported` only after its fixture tests pass for the recorded tool version;
- `experimental` when the dialect or upstream contract is unstable;
- `deprecated` for at least one minor Agentic Kit release before removal.

The weekly workflow checks every registry channel and its adapter fixture. A new
upstream release is not advertised as supported until the registry version,
tested date, semantic gaps and golden output have been reviewed together.

Breaking schema changes require a new schema version and migration path.
Compatibility workarounds must remain versioned and explain the semantic gap;
they must not silently relax canonical policy.
