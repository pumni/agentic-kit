# Executable Evaluation

`evals/corpus.yaml` defines nine representative tasks over Go, TypeScript,
Python and monorepo fixtures.

```text
agentic-kit eval validate
agentic-kit eval compare --observations observations.yaml
```

Comparison requires every task under all four profiles:

- native tool only;
- native plus repository instructions;
- native plus Agentic Kit core;
- native plus the relevant optional pack.

The report measures accepted-change rate, time, human intervention, rework,
escaped defects, false-positive findings and unverified claims. Token and cost
totals are included only when every observation supplies them. Missing or
duplicate matrix cells fail closed.

Do not ship a custom skill or agent based only on intuition; require a measured
improvement over the native and core profiles.
