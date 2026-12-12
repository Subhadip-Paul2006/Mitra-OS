# Memory Consolidation

**Status: PROPOSED; documentation only; no consolidation implemented.**
**Execution mode: documentation only.**

## Purpose

Define controlled background memory maintenance: duplicate consolidation, conversation summarization, preference updates, stale information detection, contradiction resolution, expiration, archiving, and user-requested deletion.

## Consolidation operations

| Operation | Description | Trigger |
|-----------|-------------|---------|
| Duplicate consolidation | Merge duplicate memory records | Scheduled or on idle |
| Conversation summarization | Summarize older conversation turns | TTL or size pressure |
| Preference updates | Update preferences from confirmed inferences | Scheduled |
| Stale information detection | Find expired or outdated memories | Time-based |
| Contradiction resolution | Resolve conflicting memory records | On detection |
| Expiration | Mark expired memories for deletion | expiration_time reached |
| Archiving | Move old memories to archive storage | Retention policy |
| User-requested deletion | Delete specific memories or categories | User action |
| Storage reclamation | Reclaim space after deletions | On storage pressure |

## Consolidation invariants

- Source provenance is preserved when consolidating memories.
- Summaries are not exact replacements for source evidence; source references are retained.
- Exact source evidence is never replaced by an unsupported summary.
- Consolidation runs on a schedule or on idle; it is not continuous.
- Users can inspect, disable, or adjust consolidation.

## Deletion propagation

When a memory is deleted, deletion propagates across:

1. Primary storage (SQLite)
2. Search indexes (FTS5)
3. Vector indexes (if embeddings enabled)
4. Cached responses
5. Derived summaries
6. Backups (subject to documented retention)
7. Pending background tasks

Physical deletion guarantees are limited by the actual storage technology's capabilities. Backups may retain deleted data until the next backup cycle.

## Mermaid consolidation sequence

```mermaid
sequenceDiagram
    participant Scheduler as Consolidation scheduler
    participant Store as SQLite store
    participant Index as FTS5 index
    participant Cache as Response cache
    participant Summary as Derived summaries
    participant Backup as Backups
    Scheduler->>Store: scan for duplicates / expired
    Store-->>Scheduler: candidate records
    Scheduler->>Store: merge duplicates
    Store-->>Scheduler: merged
    Scheduler->>Index: update index entries
    Index-->>Scheduler: index updated
    Scheduler->>Cache: invalidate cached responses
    Cache-->>Scheduler: cache invalidated
    Scheduler->>Summary: update derived summaries
    Summary-->>Scheduler: summaries updated
    Scheduler->>Backup: mark for backup update
    Backup-->>Scheduler: backup marked
    Scheduler->>Scheduler: record consolidation event
```

## Mermaid deletion propagation

```mermaid
flowchart TD
    Delete[Deletion request] --> Primary[Delete from primary storage]
    Primary --> FTS[Delete from FTS5 index]
    FTS --> Vector{Vector index?}
    Vector -- Yes --> VDel[Delete from vector index]
    Vector -- No --> Cache[Delete from cached responses]
    VDel --> Cache
    Cache --> Summary[Delete from derived summaries]
    Summary --> Backup[Mark for backup update]
    Backup --> Audit[Record deletion audit]
```

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — memory_record, deletion_record schemas.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — retention, index maintenance, backup.
- [TEMPORAL_MEMORY.md](TEMPORAL_MEMORY.md) — contradiction resolution.
- [ADR-0048](../../../decisions/ADR-0048.md) — memory consolidation decision.
- [ADR-0051](../../../decisions/ADR-0051.md) — user-controlled forgetting.