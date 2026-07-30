# Multi-agent Workflow

## Default

Use one primary agent. Delegate only independent work.

## Good delegation

- codebase exploration;
- documentation/API verification;
- test gap analysis;
- security review;
- independent modules with stable interface.

## Bad delegation

- multiple agents editing the same central file;
- sequential work disguised as parallel work;
- unclear ownership;
- no integration test;
- no cost or concurrency cap.

## Write parallelism checklist

- [ ] Each agent has a worktree.
- [ ] Ownership paths do not overlap.
- [ ] Interface contract is documented.
- [ ] Merge order is known.
- [ ] Integration verification exists.
- [ ] Agent concurrency is bounded.
- [ ] One owner resolves conflicts and signs off evidence.
