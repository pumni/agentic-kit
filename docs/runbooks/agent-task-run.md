# Runbook: Agent Task Run

## Start

```bash
cargo run -p agentic-kit-cli -- validate
cargo run -p agentic-kit-cli -- doctor
```

Nếu cần isolation, tạo branch/worktree bằng Git hoặc cơ chế native của coding tool.
Agentic Kit không quản lý worktree.

## During execution

- Keep one coherent outcome.
- Record material decisions in the plan or PR.
- Run the narrowest configured verification profile after meaningful edits.
- Stop when evidence contradicts the plan; update the plan.

## Handoff

```bash
cargo run -p agentic-kit-cli -- verify --profile handoff
cargo run -p agentic-kit-cli -- evidence show
git diff --check
```

## Cleanup

Use Git/tool-native cleanup. Never delete a worktree with uncommitted work without
explicit owner approval.
