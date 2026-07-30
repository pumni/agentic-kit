# Architecture

## System purpose

Agentic Kit v2 là Rust CLI và specification độc lập vendor để chuẩn hóa repository
contract, capability policy, deterministic verification và evidence.

## Context diagram

```mermaid
flowchart LR
  User[User or client] --> App[Application]
  App --> DB[(Primary data store)]
  App --> External[External services]
```

## Major components

| Component | Responsibility | Owns data | Public contract |
|---|---|---|---|
| Specification | Parse và validate canonical YAML/schema | Project, policy, task contracts | `.agentic/`, `schemas/` |
| Runner and evidence | Execute structured argv and record facts | Logs and evidence bundles | CLI commands |
| Adapter framework | Map enforceable policy to native config | Generated files and lock hashes | `render` |
| Migration and scaffold | Initialize and safely migrate projects | Migration report | `init`, `migrate`, `clean` |

## Dependency direction

```text
delivery / UI / transport
→ application services
→ domain
← repository interfaces
← infrastructure implementations
```

Chi tiết: `docs/architecture/dependency-rules.md`.

## Runtime entry points

- `agentic-kit validate`
- `agentic-kit doctor`
- `agentic-kit verify`
- `agentic-kit render`

## Data flow

1. Maintainer khai báo canonical project và policy specs.
2. CLI validate schema và semantic invariants.
3. Runner chạy deterministic argv checks.
4. Evidence ledger ghi repository/config hash, exit codes và logs.
5. Adapters chỉ render policy mappings enforceable.

## Trust boundaries

- User input
- Network input
- Database content
- Queue/event payloads
- Third-party tool output
- Agent/MCP/plugin output

## Invariants

Xem `docs/quality/invariants.md`.

## Deployment and rollback

CLI được phát hành dưới dạng binary đa nền tảng. Generated changes rollback bằng
lock-aware clean hoặc revert commit đã áp dụng.

## Known risks and debt

- Vendor security semantics thay đổi theo version và platform.
- Một số required policies cần managed settings hoặc container enforcement.
- Compatibility claims chỉ có giá trị cho versions trong registry.
