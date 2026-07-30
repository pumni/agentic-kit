# Architecture

## System purpose

`<Mô tả hệ thống, người dùng và outcome chính.>`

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
| `<component>` | `<responsibility>` | `<data>` | `<API/events>` |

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

- `<entry point>`
- `<worker>`
- `<scheduled job>`

## Data flow

1. `<input>`
2. `<validation>`
3. `<application operation>`
4. `<persistence/external effect>`
5. `<response/event>`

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

`<Mô tả deployment order, compatibility window và rollback.>`

## Known risks and debt

- `<risk>`
- `<debt>`
