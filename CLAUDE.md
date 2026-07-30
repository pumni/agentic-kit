@AGENTS.md
@docs/agent-guide.md

# Claude Code-specific guidance

- Với subsystem chưa quen, bắt đầu bằng read-only exploration.
- Dùng plan mode cho thay đổi rủi ro cao hoặc chạm nhiều domain.
- Dùng `--worktree` hoặc worktree bên ngoài cho các implementation session song song.
- Dùng subagent read-only cho exploration, review và security analysis.
- Không dùng agent team cho task tuyến tính hoặc cùng-file.
- Xem `.claude/settings.json`, hook, plugin và MCP như executable configuration cần được review.
- Không tự mở rộng permission để vượt qua guardrail.
