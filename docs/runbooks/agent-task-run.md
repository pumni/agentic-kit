# Runbook: Agent Task Run

## Start

```bash
./scripts/agent-doctor
./scripts/create-worktree <task-id>
```

## During execution

- Keep one coherent outcome.
- Record material decisions in the plan or PR.
- Run targeted checks after meaningful edits.
- Stop when evidence contradicts the plan; update the plan.

## Handoff

Use `templates/AGENT_HANDOFF.md`.

## Cleanup

```bash
git worktree list
git worktree remove <path>
git branch -d <branch>
```

Never delete a worktree with uncommitted work without explicit owner approval.
