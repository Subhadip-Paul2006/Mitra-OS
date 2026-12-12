# Offline Synchronization

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the shared offline synchronization engine: read-through caching, incremental/full sync, offline mutation queues, conflict detection, idempotency, retry/backoff, tombstones, cache freshness, sync checkpoints, network restoration, partial failure recovery, and the sync state machine.

## Sync states and transitions

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> AuthRequired : credentials needed
    AuthRequired --> Online : auth succeeded
    Online --> Syncing : sync started
    Syncing --> Online : sync complete
    Syncing --> Offline : network lost
    Offline --> Online : network restored
    Online --> PendingChanges : local mutations queued
    PendingChanges --> Syncing : sync resumed
    Online --> Conflict : conflicting changes
    Conflict --> Online : resolved manually / auto
    Online --> RateLimited : quota exhausted
    RateLimited --> Online : backoff complete
    Online --> Error : unrecoverable error
    Error --> Online : recovery / retry
    Error --> Revoked : credentials revoked
    Revoked --> AuthRequired : re-authenticate
```

### Allowed transitions

| From | To | Condition |
|------|-----|-----------|
| Disconnected | AuthRequired | credentials needed |
| AuthRequired | Online | authentication succeeded |
| Online | Syncing | sync initiated |
| Syncing | Online | sync completed successfully |
| Syncing | Offline | network lost during sync |
| Offline | Online | network restored |
| Online | PendingChanges | local mutation queued |
| PendingChanges | Syncing | sync resumed with queued changes |
| Online | Conflict | conflict detected on sync |
| Conflict | Online | conflict resolved |
| Online | RateLimited | API quota exhausted |
| RateLimited | Online | backoff period complete |
| Online | Error | unrecoverable error |
| Error | Online | recovery / retry succeeded |
| Error | Revoked | credentials revoked |
| Revoked | AuthRequired | re-authentication required |

## Sync engine components

| Component | Responsibility |
|-----------|----------------|
| Read-through cache | Cache misses fetched from source; writes go to cache then sync |
| Incremental sync | Sync only changes since last checkpoint (sync tokens) |
| Full resynchronization | Full sync on corruption or first connect |
| Offline mutation queue | Queue creates/updates/deletes while offline |
| Conflict detection | Detect local vs remote changes on same record |
| Idempotency | Retry-safe operations using operation IDs |
| Retry and backoff | Exponential backoff on transient failures |
| Tombstones | Mark deleted records for propagation |
| Cache freshness | TTL-based expiry; stale-while-revalidate |
| Sync checkpoints | Persistent sync position per connector |
| Network restoration | Auto-resume pending sync on connectivity restore |
| Partial failure recovery | Per-record success/failure; continue sync on partial failure |

## Offline mutation sequence

```mermaid
sequenceDiagram
    participant User as User
    participant App as Mitra Feature
    participant SE as Sync Engine
    participant Q[Mutation Queue]
    participant Cache[Offline Cache]
    participant Remote[Remote Service]

    User->>App: create/edit record (offline)
    App->>SE: submit mutation
    SE->>Cache: write optimistically
    Cache-->>SE: cached
    SE->>Q: enqueue mutation (operation ID)
    Q-->>SE: enqueued
    SE-->>App: acknowledged (pending sync)
    note over SE: mutation syncs to Remote when online
    SE->>Remote: replay mutation (idempotent)
    Remote-->>SE: acknowledged
    SE->>Q: dequeue mutation
    SE->>Cache: mark synced
```

## Conflict resolution workflow

```mermaid
flowchart TD
    Start[Sync: local vs remote version differ]
    Det[Detect conflict: ETag / timestamp / revision token]
    Auto[Attempt automatic merge]
    Success[Merge succeeds: apply merged version]
    Fail[Merge fails / ambiguous]
    Surface[Surface conflict to user]
    Choose[User chooses local / remote / manual edit]
    Apply[Apply chosen resolution]
    Tombstone[Propagate deletion if tombstone wins]

    Start --> Det
    Det -->|version differs| Auto
    Auto -->|mergeable| Success
    Auto -->|conflicting fields| Fail
    Fail --> Surface
    Surface --> Choose
    Choose --> Apply
    Apply --> Tombstone
```

## Recovery after interruption

```mermaid
sequenceDiagram
    participant SE as Sync Engine
    participant Net[Network]
    participant Remote[Remote Service]

    SE->>Remote: sync in progress
    Net-->>SE: network interrupted
    SE->>SE: pause and record checkpoint
    note over SE: in-flight mutations retained in queue
    Net-->>SE: network restored
    SE->>SE: resume from checkpoint
    SE->>Remote: continue sync
    Remote-->>SE: remaining changes
    SE-->>SE: sync complete
```

## Multi-device conflict scenario

```mermaid
sequenceDiagram
    participant DevA as Device A
    participant DevB as Device B
    participant Remote[Remote Service]
    participant Cloud[Cloud / sync service]

    DevA->>Remote: edit record X (v1 -> v2)
    DevB->>Remote: edit record X (v1 -> v3) [stale base]
    Remote-->>DevA: accepted v2
    Remote-->>DevB: conflict (v3 vs v2)
    DevB->>Cloud: conflict reported
    Cloud-->>DevB: surface conflict resolution
    DevB->>Remote: resolved write (v4)
```

## Idempotency

Every mutation carries an operation ID. Replays of the same operation ID are deduplicated by the remote service, preventing duplicate creates/updates after retries or lost acknowledgments.

## Documentation-only boundary

No sync engine, mutation queue, cache, checkpoint store, or conflict resolver exists. All behavior is conceptual guidance inside Markdown only. No sync state transitions are implemented.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — connector categories.
- [CONFLICT_RESOLUTION.md](CONFLICT_RESOLUTION.md) — conflict detection and resolution details.
- [GOOGLE_CALENDAR.md](GOOGLE_CALENDAR.md) — calendar-specific sync.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — sync concurrency and cache size profiles.
