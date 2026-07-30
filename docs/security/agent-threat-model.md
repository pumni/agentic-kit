# Agent Threat Model

The machine-readable source is `.agentic/policy.yaml`. It maps each threat to:

- protected assets;
- required controls;
- an actual enforcement layer;
- deterministic tests;
- an owner;
- explicit residual risk when enforcement is unavailable.

Run:

```text
agentic-kit policy lint
```

The linter rejects dangerous unacknowledged capabilities, permission bypass,
unpinned integrations, unacknowledged external-write integrations and production
credentials. A required control without enforcement fails unless residual risk
is explicit. Prose, regex command guards and permission prompts are not treated
as OS security boundaries.
