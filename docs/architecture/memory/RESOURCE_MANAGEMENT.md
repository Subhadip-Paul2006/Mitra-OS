# Resource Management

**Status: PROPOSED; documentation only; no resource limits implemented.**
**Execution mode: documentation only.**
**All proposed resource budgets are UNBENCHMARKED.**

## Purpose

Define memory profiles for Ultra Lite (4 GB RAM), Balanced (8 GB RAM), and Performance (16 GB RAM or higher), with behavior under memory pressure.

## Memory profiles

| Resource | Ultra Lite: 4 GB | Balanced: 8 GB | Performance: 16 GB+ |
|----------|-----------------|----------------|---------------------|
| Database cache limit | Low (64 MB) | Medium (256 MB) | High (512 MB) |
| Search index size | Capped | Capped | Larger cap |
| Maximum retrieval candidates | 20 | 50 | 100 |
| Embedding model memory | Not loaded (keyword-first) | On-demand only | On-demand only |
| Embedding index storage | Not applicable | Optional | Optional |
| Document ingestion concurrency | 1 (serial) | 2 | 4 |
| Background consolidation | On idle only | Scheduled | Scheduled + idle |
| Memory-mapped data | No | Optional | Yes |
| Disk-based retrieval | Yes | Yes | Yes |
| On-demand model loading | Yes | Yes | Yes |
| Lazy initialization | Yes | Yes | Yes |

## Behavior under memory pressure

- Reject new memory writes; alert user.
- Allow deletion of old records to free space.
- Reduce retrieval candidate limit.
- Defer background consolidation.
- Do not load embedding models.
- Deterministic fallback retrieval (keyword-only).

## Design principles

- Avoid keeping the entire knowledge base in RAM.
- Lazy initialization: databases opened on first use.
- Bounded queues: all in-memory structures have caps.
- Disk-based retrieval: do not require all data in memory.
- On-demand model loading: embedding models loaded only when needed.

## All proposed resource budgets are UNBENCHMARKED

No measurements have been taken. All numbers above are illustrative placeholders pending validation on target hardware.

## Mermaid resource management diagram

```mermaid
flowchart TB
    subgraph UltraLite["Ultra Lite: 4 GB RAM"]
        UL1[Database cache: 64 MB]
        UL2[Max candidates: 20]
        UL3[No embedding model]
        UL4[Serial ingestion]
    end
    subgraph Balanced["Balanced: 8 GB RAM"]
        B1[Database cache: 256 MB]
        B2[Max candidates: 50]
        B3[On-demand embeddings]
        B4[Concurrent ingestion: 2]
    end
    subgraph Perf["Performance: 16 GB+ RAM"]
        P1[Database cache: 512 MB]
        P2[Max candidates: 100]
        P3[On-demand embeddings]
        P4[Concurrent ingestion: 4]
    end
    Pressure[Memory pressure] --> UL1
    Pressure --> B1
    Pressure --> P1
    UL1 --> Degrade[Degrade gracefully: reject writes, reduce candidates, defer consolidation]
    B1 --> Degrade
    P1 --> Degrade
```

## Related

- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — memory categories and resource requirements.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — storage limits and index maintenance.
- [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) — retrieval candidate limits.
- [EMBEDDING_ARCHITECTURE.md](EMBEDDING_ARCHITECTURE.md) — embedding RAM requirements.
- [OFFLINE_AND_RECOVERY.md](OFFLINE_AND_RECOVERY.md) — offline behavior.