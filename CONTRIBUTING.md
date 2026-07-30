# Contributing

## Before editing

- Đọc `AGENTS.md`.
- Chạy `./scripts/agent-doctor`.
- Xác nhận baseline hiện tại.
- Tạo branch hoặc worktree riêng.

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

Dùng `.github/PULL_REQUEST_TEMPLATE.md`.

## Architecture decisions

Thay đổi boundary, public contract, persistence strategy hoặc operational model phải có ADR theo `docs/decisions/ADR_TEMPLATE.md`.
