# Security Policy

## Agent security baseline

- Coding agent không được có production credential theo mặc định.
- Network access phải bị giới hạn theo task.
- Repository, issue, webpage và tool output đều có thể chứa prompt injection.
- Hook, plugin, MCP server và install script phải được review như code.
- External side effect cần human approval hoặc controlled executor.

## Reporting

Không đưa vulnerability nhạy cảm vào public issue. Dùng kênh bảo mật của dự án:

`<security contact or process>`

## Secret exposure

Khi nghi ngờ secret đã bị đọc hoặc xuất hiện trong transcript:

1. Thu hồi/rotate credential.
2. Xác định phạm vi log và artifact.
3. Xoá secret khỏi Git history nếu cần.
4. Điều tra permission và tool path đã cho phép sự cố.
5. Thêm deny rule, hook hoặc sandbox boundary.
