# Context Integration

**Status: PROPOSED; documentation only; no integration implemented.**
**Execution mode: documentation only.**

## Purpose

Integrate memory retrieval with the Phase 03 intelligence architecture: how the context engine receives and assembles context from memory and other sources.

## Context engine inputs

| Input | Source |
|-------|--------|
| Current user request | User |
| Active task state | Task subsystem |
| Relevant conversation history | Short-term memory (SQLite) |
| Retrieved memories | Semantic/episodic memory (SQLite) |
| Retrieved document excerpts | Document index (FTS5) |
| Connector results | Connector memory (SQLite) |
| Project constraints | Project memory (SQLite) |
| Required safety instructions | Layer 0 (Phase 03) |

## Context assembly

1. Start with Layer 0 (mandatory safety instructions — never removed).
2. Add Layer 1 (task context) from active task state.
3. Add Layer 2 (conversation context) from recent conversation history.
4. Retrieve Layer 3 (retrieved context) from memory: minimum relevant information, not complete database.
5. Add Layer 4 (specialized context) from task-specific policies.
6. Optionally add Layer 5 (extended reasoning) only when required.
7. Apply token allocation per layer.
8. Remove duplicates.
9. Preserve source provenance and references.
10. Apply privacy filtering before provider transmission.

## Prioritization

- Layer 0 (safety) is highest priority; never compressed or removed.
- Memory retrieval respects token budget; Layer 3 is truncated first if over budget.
- Recent, verified memories are prioritized over old, unverified ones.
- Project-scoped memories are prioritized within project context.

## Token allocation

- Per-layer token caps are configurable.
- Total token budget respects provider context window.
- Layer 3 (memory) has a configurable cap; not all memory is loaded.
- Retrieval returns minimum relevant information.

## Privacy filtering

- Sensitive data is redacted before provider transmission.
- Restricted medical/credential memory is never sent to free AI providers.
- Source provenance is preserved even after redaction.

## Mermaid context assembly

```mermaid
flowchart TB
    Req[Current user request] --> L0[Layer 0: safety instructions]
    Task[Active task state] --> L1[Layer 1: task context]
    Conv[Conversation history] --> L2[Layer 2: conversation context]
    Mem[Memory retrieval] --> L3[Layer 3: retrieved context]
    Proj[Project constraints] --> L4[Layer 4: specialized context]
    Ext[Extended reasoning?] --> L5[Layer 5: extended context]
    L0 --> Assemble[Context assembly]
    L1 --> Assemble
    L2 --> Assemble
    L3 --> Assemble
    L4 --> Assemble
    L5 --> Assemble
    Assemble --> Budget[Token budget check]
    Budget -->|Over| Compress[Compress / truncate]
    Compress --> Prepared[Prepared context]
    Budget -->|Within| Prepared
    Prepared --> Privacy[Privacy filtering]
    Privacy --> Provider[Provider-specific adaptation]
```

## Related

- [CONTEXT_MANAGEMENT.md](../../intelligence/CONTEXT_MANAGEMENT.md) — Phase 03 context layers L0–L5.
- [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) — memory retrieval mechanisms.
- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — memory categories.
- [PROJECT_MEMORY.md](PROJECT_MEMORY.md) — project memory.
- [CONNECTOR_KNOWLEDGE.md](CONNECTOR_KNOWLEDGE.md) — connector memory.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — privacy filtering.
- [ADR-0052](../../../decisions/ADR-0052.md) — context integration decision.