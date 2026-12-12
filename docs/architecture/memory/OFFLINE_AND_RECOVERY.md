# Offline Operation and Recovery

**Status: PROPOSED; documentation only; no offline/recovery implemented.**
**Execution mode: documentation only.**

## Purpose

Document behavior when network, services, quotas, connectors, storage, or the application itself fails.

## Offline scenarios

| Scenario | Behavior |
|----------|----------|
| Internet unavailable | Local keyword retrieval works; no connector sync; no AI provider calls |
| Embedding services unavailable | Not applicable — embeddings are optional and local-only |
| AI quotas exhausted | Deterministic execution; memory retrieval still works locally |
| Connector disconnected | Cached connector data available; no new sync |
| Storage full | Reject new writes; alert user; allow deletion of old records |
| Database corrupted | Read-only degraded mode; `PRAGMA integrity_check`; restore from backup |
| Document index stale | Serve from cache with staleness warning; re-index when possible |
| Crash during ingestion | Incomplete records rolled back via SQLite transaction |
| System restart during consolidation | Consolidation resumes on next idle; no data loss from transactional writes |

## Deterministic fallback retrieval

When AI inference is unavailable (offline, quotas exhausted), memory retrieval still works via SQLite keyword search (FTS5). Deterministic execution handles registered commands without AI.

## Recovery checkpoints

- SQLite transactions ensure atomic writes; incomplete ingestion is rolled back.
- Consolidation checkpoints: consolidation state is persisted; resumes on next idle.
- Incomplete indexing: re-indexed from source documents on next cycle.
- WAL mode: committed transactions survive crashes; uncommitted transactions are rolled back.

## Mermaid offline retrieval workflow

```mermaid
flowchart TD
    Req[User request] --> Network{Network available?}
    Network -- No --> Local[Local keyword retrieval FTS5]
    Network -- Yes --> Quota{AI quota available?}
    Quota -- No --> Local
    Quota -- Yes --> AI[AI inference with memory context]
    Local --> Result[Return local result]
    AI --> Result
    Local --> Cache[Cache result if cacheable]
    Cache --> Result
```

## Mermaid crash recovery workflow

```mermaid
flowchart TD
    Crash[Application crash] --> Restart[System restart]
    Restart --> WAL[WAL replay: committed transactions preserved]
    WAL --> Integrity[PRAGMA integrity_check]
    Integrity -->|Corrupt| Degrade[Read-only degraded mode]
    Integrity -->|OK| Normal[Normal operation]
    Degrade --> Restore[Restore from backup]
    Restore --> Normal
    Consolidation[Interrupted consolidation] --> Resume[Resume on next idle]
    Ingestion[Crash during ingestion] --> Rollback[SQLite transaction rollback]
```

## Related

- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — corruption detection, backup, WAL mode.
- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — offline availability per category.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — behavior under memory pressure.
- [MEMORY_INGESTION.md](MEMORY_INGESTION.md) — admission pipeline writes via transactions.
- [CONTEXT_MANAGEMENT.md](../../intelligence/CONTEXT_MANAGEMENT.md) — Phase 03 deterministic execution.