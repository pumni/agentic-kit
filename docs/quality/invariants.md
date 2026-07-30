# Quality Invariants

- Required verification checks always execute or fail.
- Default command execution is argv-based and never shell-parsed.
- Evidence records repository/config hashes, exit status, duration and logs.
- Machine facts and agent-authored claims remain separate.
- Generated paths stay inside the repository and modified output is not overwritten.
- Unsupported policy-to-vendor mappings fail closed.
- Stable and experimental dialects are distinct compatibility entries.
- Baseline generation contains only selected tools and no generic skill/agent.
- Optional pack source is canonical and vendor copies are generated.
- Release artifacts include checksum, SBOM and provenance.

Each invariant maps to a Rust regression test, policy rule, compatibility fixture
or CI gate.
