# Local Setup

## Prerequisites

- Git
- Rust stable toolchain
- No production credentials

## Setup

```bash
cargo build
cargo run -- validate
cargo run -- doctor
```

## Baseline verification

```bash
cargo run -- verify --profile handoff
```

## Troubleshooting

Document exact fixes for recurring environment failures. Avoid instructions that depend on undocumented machine state.
