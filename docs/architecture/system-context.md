# System Context

| Actor/system | Direction | Contract |
|---|---|---|
| Maintainer | input | project, policy, task and plan specifications |
| Coding harness | both | native config in; evidence and claims out |
| CI | input | deterministic validation, verification and compatibility commands |
| Git repository | both | source state, diff hash, generated lock and artifacts |
| Vendor adapter | output | minimal native configuration for one tested dialect |
| Release executor | output | binaries, checksums, SBOM and provenance attestation |

Repository YAML, legacy config and vendor output are untrusted inputs. Process
execution, generated paths, credentials, network access and release authority are
separate trust boundaries. Agentic Kit maps and diagnoses these boundaries; it
does not implement an OS sandbox or deployment executor.
