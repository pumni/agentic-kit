# Executable evaluation

Validate the representative corpus:

```text
agentic-kit eval validate
```

Each vendor/tool run records one observation for every task under all four
profiles:

1. `native-tool-only`
2. `native-plus-agents`
3. `native-plus-kit-core`
4. `native-plus-kit-pack`

Compare a complete observation set:

```text
agentic-kit eval compare --observations path/to/observations.yaml
```

The harness rejects missing or duplicate cells rather than producing a partial
comparison. Tokens and cost are optional, but when any row lacks them the
aggregate is reported as unavailable.
