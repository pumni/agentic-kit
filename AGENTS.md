# Repository Agent Guide

> Thay các placeholder trước khi dùng trong dự án thật.

## Mục đích

Repository này chứa `<mô tả hệ thống và giá trị sản phẩm>`.

## Đọc trước

1. `docs/agent-guide.md`
2. `ARCHITECTURE.md`
3. `docs/development/local-setup.md`
4. `docs/development/testing.md`
5. Execution plan trong `docs/plans/active/` nếu task có plan

## Bản đồ repository

- `src/` — source code chính
- `tests/` — test
- `docs/` — kiến trúc, quyết định và runbook
- `scripts/` — command ổn định dành cho người và agent
- `<thêm các package/domain thật>`

## Command chuẩn

Không đoán command. Đọc `scripts/project-commands.conf`.

- Setup: `./scripts/bootstrap`
- Kiểm tra môi trường: `./scripts/agent-doctor`
- Targeted test: `./scripts/test-targeted <target>`
- Full verification: `./scripts/verify`
- Architecture check: `./scripts/check-architecture`

## Quy tắc kiến trúc

- Tuân thủ dependency direction trong `docs/architecture/dependency-rules.md`.
- Domain logic không phụ thuộc framework, transport hoặc persistence implementation.
- Validate dữ liệu không đáng tin tại system boundary.
- Authorization phải được kiểm tra ở server-side boundary phù hợp.
- Không tạo circular dependency.
- Không sửa generated file trực tiếp.

## Working agreement

- Giữ diff trong phạm vi task.
- Không trộn feature, refactor, formatting và dependency upgrade không liên quan.
- Đối với bug, thêm regression test khi có thể.
- Không thêm production dependency nếu chưa chứng minh nhu cầu.
- Không thay public API mà không mô tả compatibility.
- Không vô hiệu hoá test, linter hoặc security control để làm CI pass.
- Không đọc `.env`, secret store hoặc credential trừ khi task được cấp quyền rõ ràng.
- Không push, publish, deploy, merge hoặc thực hiện external side effect nếu chưa được yêu cầu và phê duyệt.

## Planning depth

- Task nhỏ, local, reversible: inspect → edit → targeted check.
- Task trung bình: brief plan trong session.
- Task lớn/rủi ro: tạo execution plan từ `docs/plans/PLAN_TEMPLATE.md`.

## Multi-agent

- Ưu tiên một agent chính.
- Dùng subagent cho exploration, documentation, test analysis hoặc review độc lập.
- Chỉ cho nhiều agent chỉnh code khi ownership không chồng lấn.
- Mỗi luồng write song song phải dùng branch/worktree riêng.
- Agent chính phải tổng hợp evidence và giải quyết mâu thuẫn.

## Definition of done

Trước khi handoff:

1. Review toàn bộ `git diff`.
2. Chạy targeted checks phù hợp.
3. Chạy `./scripts/verify` cho thay đổi không tầm thường.
4. Chạy `git diff --check`.
5. Báo cáo:
   - thay đổi gì;
   - file nào;
   - command nào đã chạy;
   - kết quả;
   - assumption;
   - phần chưa kiểm chứng;
   - residual risk;
   - rollback note khi liên quan.

Không tuyên bố hoàn thành khi chưa có evidence.
