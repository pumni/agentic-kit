# Agentic Kit

Bộ khung repository để làm việc an toàn và có hệ thống với **Claude Code**, **Codex CLI** và **OpenCode**.

Phiên bản này ưu tiên:

- repository là nguồn tri thức chính;
- một task run cho một outcome rõ ràng;
- kiểm chứng bằng command có exit code;
- quyền tối thiểu và network bị giới hạn mặc định;
- review độc lập với implementation;
- worktree cho các luồng chỉnh code song song;
- skills cho quy trình lặp lại;
- hooks và CI cho invariant bắt buộc;
- evidence thay cho lời khẳng định “đã xong”.

## Bắt đầu

1. Copy các file trong kit này vào root repository.
2. Thay mọi đoạn `<...>` bằng thông tin dự án thật.
3. Chỉnh các command trong `scripts/project-commands.conf`.
4. Chạy:

   ```bash
   ./scripts/agent-doctor
   ./scripts/bootstrap
   ./scripts/verify
   ```

5. Review kỹ các file cấu hình trước khi commit:

   - `.claude/settings.json`
   - `.codex/config.toml`
   - `opencode.json`
   - mọi hook, plugin và MCP server

## Cấu trúc chính

```text
AGENTS.md                    Hướng dẫn chung cho agent
CLAUDE.md                    Entry point riêng cho Claude Code
.claude/                     Permission, subagent, hook và skill Claude Code
.codex/                      Config, custom agent và skill Codex
.opencode/                   Agent, command và skill OpenCode
opencode.json                Permission baseline OpenCode
docs/                        Kiến trúc, workflow, plan và runbook
scripts/                     Bootstrap, verification và worktree utilities
.github/                     CI, issue và pull request templates
examples/                    Automation mẫu không tự kích hoạt
```

## Triết lý sử dụng

Workflow mặc định:

```text
Classify risk
→ prepare environment
→ explore just enough
→ choose planning depth
→ implement incrementally
→ verify continuously
→ produce evidence
→ independent review
→ deterministic CI
→ human decision
```

Không dùng multi-agent như mặc định. Chỉ phân tách khi công việc độc lập và mỗi nhánh có ownership rõ.

## Các file cần tuỳ biến ngay

- `AGENTS.md`
- `ARCHITECTURE.md`
- `docs/agent-guide.md`
- `scripts/project-commands.conf`
- `.claude/settings.json`
- `.codex/config.toml`
- `opencode.json`

## Lưu ý bảo mật

Cấu hình trong kit là baseline, không phải security boundary hoàn chỉnh.

- Không commit secret.
- Không cấp production credential cho coding agent thông thường.
- Không chạy hook hoặc plugin từ repository lạ trước khi review.
- Không bật full filesystem/network access chỉ để giảm số approval.
- Những thao tác irreversible phải đi qua executor riêng và human approval.

## Tài liệu kèm theo

- `docs/REPORT.md`: báo cáo nền tảng.
- `docs/workflows/standard-task-run.md`: SOP thực thi task.
- `docs/security/agent-threat-model.md`: threat model.
- `docs/quality/evaluation.md`: cách đánh giá agent và workflow.
