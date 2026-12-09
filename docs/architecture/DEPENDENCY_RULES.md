# Dependency rules

## Direction

```mermaid
flowchart BT
    Desktop[Mitra Desktop] --> Core[Mitra Core contracts]
    Voice[Mitra Voice] --> Core
    Brain[Mitra Brain] --> Core
    Connect[Mitra Connect] --> Core
    Tasks[Mitra Tasks] --> Core
    System[Mitra System] --> Core
    Research[Mitra Research] --> Core
    Code[Mitra Code] --> Core
    Health[Mitra Health] --> Core
```

This simplified view states the inward dependency rule. The complete planned dependency list is in [the registry](../../registry/subsystems.toml). Mitra Core domain contracts must not depend on Mitra Desktop, provider or Windows adapter crates. Platform adapters implement inward contracts. Mitra Health may request information from Mitra Brain but cannot authorize clinical or system actions.

## Decision gate

No runtime dependency is added during documentation-only phases. Before any later adoption, check license, maintenance, known vulnerabilities, Windows/MSVC build, native libraries, binary size, idle RAM, failure modes and replaceability. Record alternatives and a tested rationale in an ADR. Reject cycles, privilege shortcuts and mandatory Python/Node/Docker/WSL end-user requirements. See [technology matrix](TECHNOLOGY_VALIDATION_MATRIX.md) and [engineering standards](../governance/ENGINEERING_STANDARDS.md).
