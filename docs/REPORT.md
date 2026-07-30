# Báo cáo nền tảng: phát triển phần mềm bằng coding agent

**Cập nhật:** 30-07-2026

## 1. Luận điểm trung tâm

Đơn vị cần tối ưu không phải prompt hay số dòng code. Đó là một **task run** có:

- intent rõ;
- checkout/worktree xác định;
- tool và quyền hạn giới hạn;
- execution trace;
- validation evidence;
- diff;
- residual risk;
- recovery path.

Coding agent đáng tin cậy là sản phẩm của model **và** harness:

```text
Reliability
≈ intent clarity
× repository legibility
× feedback quality
× verification strength
× containment
× recovery capability
÷ context noise
÷ coordination overhead
```

Đây là mô hình tư duy, không phải công thức toán học.

## 2. Thứ tự trưởng thành

```text
Repository dễ đọc
→ command ổn định
→ verified single-agent execution
→ permission và sandbox
→ skills/hooks
→ independent review
→ task corpus và eval
→ worktree/subagent
→ parallel orchestration
→ bounded automation
```

Multi-agent không phải điểm khởi đầu. Nếu một agent chưa làm task đáng tin cậy, nhiều agent chỉ tạo thêm luồng bất định.

## 3. Vai trò của ba công cụ

### Claude Code

Phù hợp với workflow terminal tương tác sâu, project settings, hooks, custom subagents, worktree và quản trị context.

### Codex CLI

Phù hợp với instruction phân cấp qua `AGENTS.md`, sandbox/approval rõ, custom agents, skills và non-interactive automation trong hệ sinh thái Codex.

### OpenCode

Phù hợp khi cần harness mã nguồn mở, lựa chọn nhiều provider, agent/permission tuỳ biến và khả năng tái sử dụng conventions như `AGENTS.md` và skills.

Không chọn chỉ bằng benchmark model. Cần đánh giá:

- security model;
- extension model;
- team workflow;
- auditability;
- cost;
- provider strategy;
- khả năng tái tạo environment.

## 4. Repository-native context

Durable knowledge phải nằm trong repository:

- architecture;
- command;
- dependency rule;
- decision;
- runbook;
- test strategy;
- definition of done.

`AGENTS.md`/`CLAUDE.md` chỉ nên là entry point ngắn. Procedure dài chuyển thành skill; invariant bắt buộc chuyển thành test, hook hoặc linter.

## 5. Adaptive planning

- Task nhỏ: inspect → edit → targeted check.
- Task trung bình: brief plan → vertical slices → verification.
- Task rủi ro: versioned plan → isolated execution → checkpoints → independent review.

Plan phải cập nhật khi evidence mới làm thay đổi hiểu biết. Không biến planning thành nghi thức cứng.

## 6. Context management

Giữ session khi outcome và lịch sử quyết định còn liên quan. Tạo session mới khi:

- task không liên quan;
- chuyển từ discovery/spec sang implementation lớn;
- reviewer cần độc lập;
- context bị command output và assumption cũ làm nhiễu.

Dùng subagent như context firewall cho exploration, log analysis và documentation research.

## 7. Verification

Verification ladder:

```text
format
→ static analysis
→ typecheck
→ unit
→ contract
→ integration
→ end-to-end
→ runtime observation
```

Trong quá trình làm: targeted checks. Trước handoff: full checks phù hợp và evidence.

## 8. Review

Reviewer phải có context độc lập và output tái tạo được. Không đánh giá reviewer bằng số comment; đo valid finding, false positive, missed defect và triage cost.

## 9. Security

Approval prompt không phải boundary đủ mạnh. Ưu tiên:

- OS/container sandbox;
- minimum credential;
- controlled egress;
- deny destructive actions;
- audit;
- human approval cho external/irreversible side effect.

Repository, issue, webpage, package, MCP output và plugin đều có thể chứa prompt injection.

## 10. Automation

Phân ba lớp:

- deterministic gate: test, lint, typecheck, schema, secret scan;
- agentic advisory: semantic review, risk analysis;
- agentic remediation: draft patch/PR.

Tự merge/publish/deploy chỉ sau khi scope rất hẹp, rollback tốt và eval cho thấy độ tin cậy đủ cao.

## 11. Kết luận

Workflow hiện đại nhất không phải workflow có nhiều agent nhất. Đó là workflow làm cho agent:

- dễ làm đúng;
- khó làm sai;
- dễ biết khi sai;
- rẻ để phục hồi;
- và biến lỗi lặp lại thành cải tiến lâu dài của repository.
