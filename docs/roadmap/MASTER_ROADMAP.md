# Master roadmap

## Execution boundary

The owner has directed that upcoming phases remain documentation, research, architecture design and engineering governance only. Implementation begins only after explicit authorization. Existing minimal Rust foundation remains; no new crate, feature or runtime dependency is planned here.

```mermaid
gantt
    title Documentation-first roadmap (sequence only)
    dateFormat  YYYY-MM-DD
    section Foundation
    Phase 01 review and rename       :done, p1, 2026-12-09, 1d
    section Design
    Mitra Core and task design        :p2, after p1, 7d
    Provider and connector research  :p3, after p2, 7d
    Voice and Windows design          :p4, after p3, 7d
    Security and performance review  :p5, after p4, 7d
```

Dates and durations in the chart are illustrative sequencing aids, not commitments. Each documentation phase closes with consistent requirements, diagrams, ADR status, security review and acceptance evidence. Phase 02 focuses on design of Mitra Core, event bus, configuration and task lifecycle. Later design phases address local tasks/storage, model routing, voice, connectors, Windows integration, Desktop and installer. No implementation phase starts automatically.
