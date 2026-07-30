# Agentic Kit v2

## Outcome

Refactor Agentic Kit thành control layer độc lập vendor: canonical project/task/policy
specifications, deterministic verification, machine evidence, adapters có compatibility
contract, migration v1 và executable evaluation.

## Current behaviour and evidence

- V1 là scaffold tài liệu/config với command shell được `source` và chạy qua `bash -lc`.
- PR 1 trong working tree đã làm bootstrap/verification fail-closed.
- Regression suite PR 1 có 10 test pass; placeholder scan, manifest validation và
  `git diff --check` pass.
- Go toolchain chưa có trong môi trường local tại thời điểm bắt đầu PR 2.

## Scope

- PR 2: Rust CLI, canonical schemas, argv runner và evidence artifacts.
- PR 3: capability policy, adapter interface, deterministic rendering và drift lock.
- PR 4: Claude, Codex và OpenCode adapters với compatibility fixtures.
- PR 5: minimal init scaffold và safe v1 migration/dry-run.
- PR 6: semantic policy linter và threat-control validation.
- PR 7: executable fixture/task corpus và profile comparison harness.
- PR 8: release/compatibility pipeline, checksums, SBOM và support matrix.

## Non-goals

- Agent runtime, model router, memory, worktree manager, sandbox hoặc permission UX riêng.
- Generic reviewer/agent/skill trong generated baseline.
- Push, publish, deploy hoặc tạo GitHub PR khi chưa có yêu cầu riêng.

## Proposed design

- Rust CLI tại `crates/agentic-kit-cli`.
- Core crates/modules cho `spec`, `runner`, `evidence`, `policy`, `doctor`,
  `adapters`, `render` và `migrate`.
- JSON Schemas versioned trong `schemas/`; YAML là canonical authoring format.
- Process execution nhận `argv`, timeout và context cancellation, không qua shell
  trong default path.
- Generated outputs có source hash trong `.agentic/lock.json`; render conflict
  fail closed.

## Files and interfaces

- `.agentic/project.yaml`, `.agentic/policy.yaml`, `.agentic/lock.json`.
- CLI: `validate`, `doctor`, `verify`, `evidence show`, sau đó `init`, `render`,
  `migrate`, `clean`, `pack`.
- Evidence JSON và per-check stdout/stderr artifacts.

## Data or migration strategy

- Schemas bắt đầu ở version 1.
- V1 shell config chỉ được đọc bởi migration parser; default v2 runner không source
  hoặc thực thi nội dung đó.
- Migration mặc định dry-run và không xóa/overwrite file modified.

## Security and trust boundaries

- Project specs và task specs là untrusted repository input.
- Process runner không shell-parse `argv`.
- Paths artifact/generated phải bị giới hạn trong repository.
- Adapter phải fail khi required capability không thể enforce tương đương.
- External writes, publishing và production authority nằm ngoài CLI mặc định.

## Verification strategy

- Unit tests cho parsing, schema validation, runner timeout/cancellation và hashing.
- Integration tests chạy helper subprocess và kiểm tra evidence/log artifacts.
- Golden tests cho adapters và migration fixtures.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test --all-targets`, repository verification và `git diff --check`.
- GitHub Actions trên Linux, macOS và Windows ở PR 2 trở đi.

## Rollback

Mỗi PR là một vertical slice độc lập. Revert PR tương ứng; giữ v1 fail-closed scripts
cho tới khi CLI v2 có migration và parity evidence.

## Risks and unknowns

- Tool config dialect có thể drift; compatibility registry phải ghi version/test date.
- Sandbox/network semantics khác nhau giữa vendors.
- Rust YAML/schema dependencies cần pin và kiểm tra supply chain.

## Progress log

- [x] PR 1 — fail-closed verification và regression evidence.
- [x] PR 2 — Rust CLI và schemas.
- [x] PR 3 — canonical policy và adapter framework.
- [x] PR 4 — vendor adapters và compatibility fixtures.
- [x] PR 5 — minimal scaffold và v1 migration.
- [x] PR 6 — policy linter và threat-control matrix.
- [x] PR 7 — executable eval corpus.
- [x] PR 8 — release và compatibility pipeline.

## Decision log

| Date | Decision | Evidence | Consequence |
|---|---|---|---|
| 2026-07-30 | Giữ PR 1 shell layer tạm thời | 10 regression tests pass | Có fail-closed safety trong khi core Rust được xây |
| 2026-07-30 | Chuyển implementation language từ Go sang Rust | Go chưa có; Rust 1.97.1 stable đã sẵn và đáp ứng standalone/cross-platform/argv requirements | PR 2–8 dùng Cargo; không tiếp tục cài Go |
| 2026-07-30 | PR 2 hoàn thành | 11 Rust tests, CLI handoff evidence, 10 shell regressions và schema syntax đều pass | Bắt đầu PR 3 trên canonical spec/runner đã kiểm chứng |
| 2026-07-30 | PR 3 hoàn thành | 18 Rust tests pass; render idempotency, drift refusal, path containment, golden bytes và unsupported policy failure được test | Vendor-specific semantic mappings chuyển sang PR 4 |
| 2026-07-30 | PR 4 hoàn thành | 25 Rust tests pass; tool versions Codex 0.146.0, Claude 2.1.220 và OpenCode 1.18.9 được ghi registry; golden fixtures và legacy diagnostics pass | Bắt đầu minimal scaffold và migration v1 ở PR 5 |
| 2026-07-30 | PR 5 hoàn thành và payload v1 được loại bỏ | 32 Rust tests pass; `validate`, `doctor`, `render --check`, handoff verification và `git diff --check` pass; init có preflight, migration dry-run/refusal và conditional scaffold được test | Baseline chuyển hoàn toàn sang Rust CLI; bắt đầu semantic policy linter ở PR 6 |
| 2026-07-30 | PR 6 hoàn thành | 36 Rust tests pass; policy lint machine report pass; threat enforcement/residual risk, broad capability acknowledgement, unpinned integration, external-write MCP và production credential rules có regression tests | Bắt đầu executable eval corpus và four-profile comparison ở PR 7 |
| 2026-07-30 | PR 7 hoàn thành | Corpus validation báo 4 fixtures/9 tasks; four-profile matrix completeness và metric aggregation có regression tests | Bắt đầu release/compatibility automation ở PR 8 |
| 2026-07-30 | PR 8 hoàn thành | 45 Rust tests pass; compatibility, eval và policy gates pass; optional database pack và ExecutionPlan schema được kiểm thử; CycloneDX SBOM được tạo; release/weekly workflows parse hợp lệ | Chạy handoff verification và review toàn diff của v2 |
