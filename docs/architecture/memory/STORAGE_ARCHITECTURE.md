# Persistent Storage Architecture

**Status: PROPOSED; documentation only; no storage implemented.**
**Execution mode: documentation only.**

## Purpose

Evaluate storage options for the Mitra OS memory subsystem and define the proposed persistent storage architecture. Prefer the simplest architecture satisfying the requirements.

## Storage evaluation

| Option | Suitability | Reasoning |
|--------|-------------|-----------|
| SQLite | Primary candidate | ADR-0005 proposes SQLite for durable local state; embedded, transactional, zero-cost, Windows-compatible, 4 GB appropriate |
| SQLite FTS5 | Recommended | Full-text search built into SQLite; keyword-first retrieval with low RAM overhead |
| Embedded key-value store | Not primary | Less query flexibility than SQLite; no built-in full-text search |
| JSON/TOML files | Supplementary | Human-readable config and export; not suitable as primary memory store |
| Local vector extensions | Optional | Evaluate only if embeddings adopted; adds complexity and RAM cost |
| External vector database | Not appropriate | Violates local-first and zero-cost invariants; mandatory external dependency |

## Proposed storage design

SQLite is the proposed primary local persistence engine for the memory subsystem. The design follows ADR-0005 (SQLite persistence) and ADR-0006 (strict zero-cost APIs).

### Database ownership

Each logical storage domain owns its SQLite database file or schema. Databases are created lazily on first write within that domain. The memory subsystem owns all databases; no other subsystem may directly access them.

### Transaction boundaries

All writes to a single database use SQLite transactions. Cross-domain writes (e.g., conversation + memory record) are coordinated by the memory admission pipeline, not by distributed transactions.

### Concurrent access

SQLite WAL (Write-Ahead Logging) mode is proposed for concurrent read/write access. Readers do not block writers; writers do not block readers. A single writer at a time is enforced by SQLite. Reader/writer coordination is handled by the memory subsystem's bounded queue.

### WAL mode trade-offs

- **Advantages:** Better concurrent read/write performance, readers don't block writers, faster commits.
- **Considerations:** WAL files grow until checkpointed; checkpoint needed on application shutdown; file locking behavior on network drives is unreliable (avoid network-drive storage).
- **Recommendation:** WAL mode enabled, with periodic checkpoint on idle and shutdown.

### Read and write coordination

Reads are served from the WAL mode database directly. Writes are serialized through a single writer per database. The memory admission pipeline coordinates write ordering for related records.

### Database migrations

Schema versions are tracked in a `schema_version` table per database. Migrations are additive only where possible; breaking changes require explicit user consent and a documented migration path. No executable migrations are created in this phase.

### Backup and recovery

- Backup: user-initiated or scheduled copy of SQLite database files.
- Recovery: restore from backup; verify integrity with `PRAGMA integrity_check` before use.
- WAL files are included in backups; checkpoint before backup where practical.

### Corruption detection

- `PRAGMA integrity_check` on database open (scheduled, not every open for performance).
- `PRAGMA foreign_key_check` after migrations.
- Corrupted database enters read-only degraded mode; user alerted with restore option.

### Storage limits

- Per-database size cap (proposed: configurable, default 500 MB for 4 GB profile).
- Per-table row caps where appropriate.
- WAL file size cap; checkpoint on threshold.
- Storage-full behavior: reject new writes, alert user, allow deletion of old records.

### Retention

- Per-category retention policies (see MEMORY_TAXONOMY.md).
- TTL-based expiry for short-term and episodic memory.
- Indefinite retention for semantic and project memory until user deletion.
- Deletion records retained for audit (see DATA_MODEL.md).

### Index maintenance

- FTS5 indexes maintained automatically by SQLite on insert/update/delete.
- Periodic `INSERT INTO ftstable(ftstable) VALUES('rebuild')` for index health.
- B-tree indexes on frequently queried columns (user_id, timestamp, category, project_id).

### Encryption requirements

- Ordinary SQLite storage is **not** assumed to be encrypted.
- Windows DPAPI is a candidate for encrypting database files or sensitive fields.
- Restricted (medical) memory domain is a candidate for separate encrypted storage.
- Encryption key portability across machines is not assumed (DPAPI binds to user/machine).

## Storage domains

Evaluate whether separate databases or logically isolated storage domains are appropriate:

| Domain | Separate database? | Reasoning |
|--------|-------------------|-----------|
| General memory | No | Logical isolation via schema/tables within primary database |
| Conversations | No | Logical isolation within primary database |
| Tasks and reminders | No | Logical isolation within primary database |
| Connector data | Optional | Separate database if connector data volume is high or revocation needs bulk deletion |
| Document indexes | Optional | Separate database or schema if full-text index is large |
| Audit records | Optional | Separate database for tamper-evidence and independent retention |
| Sensitive health information | **Yes** | Separate encrypted database domain (restricted memory) |

Avoid unnecessary database fragmentation. Start with logical isolation within one database; split only when justified by volume, revocation, or encryption requirements.

## Conceptual ER diagram

```mermaid
erDiagram
    USER ||--o{ PREFERENCE : has
    USER ||--o{ CONVERSATION : owns
    USER ||--o{ MEMORY_RECORD : owns
    USER ||--o{ TASK : owns
    USER ||--o{ PROJECT_CONTEXT : owns
    CONVERSATION ||--o{ MESSAGE : contains
    MEMORY_RECORD ||--o{ MEMORY_EVIDENCE : supported_by
    MEMORY_RECORD ||--o{ MEMORY_REVISION : has
    MEMORY_RECORD }|--|| KNOWLEDGE_SOURCE : sourced_from
    DOCUMENT ||--o{ DOCUMENT_CHUNK : contains
    MEMORY_RECORD }|--|| DOCUMENT_CHUNK : references
    TASK ||--o{ TASK_CHECKPOINT : has
    CONNECTOR ||--o{ CONNECTOR_SYNC_META : has
    RETENTION_POLICY }|--|| MEMORY_RECORD : applies_to
    DELETION_RECORD }|--|| MEMORY_RECORD : records_deletion_of
```

## Related

- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — memory categories and retention.
- [DATA_MODEL.md](DATA_MODEL.md) — conceptual schemas.
- [MEMORY_INGESTION.md](MEMORY_INGESTION.md) — admission pipeline coordinates writes.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — encryption and access controls.
- [RESTRICTED_MEMORY.md](RESTRICTED_MEMORY.md) — encrypted medical storage domain.
- [ADR-0005](../../../decisions/ADR-0005.md) — SQLite persistence decision.
- [ADR-0006](../../../decisions/ADR-0006.md) — strict zero-cost APIs decision.