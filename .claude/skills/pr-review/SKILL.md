---
name: pr-review
description: Review a branch or pull request for correctness, security and missing evidence
---

# Procedure

1. Read the task/issue and acceptance criteria.
2. Inspect the complete diff and affected call sites.
3. Identify changed contracts and trust boundaries.
4. Run targeted checks when safe.
5. Report only actionable, reproducible findings.

# Finding format

- Severity
- File and location
- Scenario
- Why it fails
- Evidence
- Smallest safe fix

Do not modify code unless explicitly asked after findings are accepted.
