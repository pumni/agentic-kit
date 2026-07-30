# Contributing

## Before editing

- Đọc `AGENTS.md`.
- Chạy `cargo run -p agentic-kit-cli -- doctor`.
- Xác nhận baseline hiện tại.
- Dùng branch hoặc worktree theo workflow Git/tool native của nhóm.

## Branch naming

```text
feat/<short-name>
fix/<short-name>
refactor/<short-name>
agent/<task-id>-<short-name>
```

## Change discipline

- Một PR cho một coherent outcome.
- Giữ diff nhỏ và có thể review.
- Không commit secret, cache hoặc local override.
- Không sửa test chỉ để hợp thức hoá implementation sai.
- Mọi behavior change cần test hoặc evidence thay thế.

## Pull request evidence

Đính kèm evidence bundle từ `.agentic/evidence/` và phân biệt machine facts với
assumptions, unverified items và residual risk.

## Architecture decisions

Thay đổi boundary, public contract, persistence strategy hoặc operational model phải có ADR theo `docs/decisions/ADR_TEMPLATE.md`.
