# Backup and Portability

**Status: PROPOSED; documentation only; no backup implemented.**
**Execution mode: documentation only.**

## Purpose

Define user-controlled memory export, conversation export, project knowledge export, database backup, restoration, migration between devices, and selective data deletion.

## Backup and export options

| Option | Description | Format |
|--------|-------------|--------|
| Memory export | Export all memory records | JSON, Markdown, CSV |
| Conversation export | Export conversation history | JSON, Markdown |
| Project knowledge export | Export project context and decisions | JSON, Markdown |
| Database backup | File-copy of SQLite databases | SQLite file |
| Backup restoration | Restore from backup file | SQLite file |
| Device migration | Migrate memory to another machine | Export + import |
| Installation-drive migration | Move to different drive | File copy |
| Selective deletion | Delete individual memories or categories | N/A |

## Export protection

- Sensitive information in exported data is protected (redacted or encrypted).
- Export files may contain personal data; user is responsible for secure handling.
- Medical/restricted data is flagged in exports.

## Encryption and key portability

- Windows DPAPI-protected data is **not** assumed to be restorable on another machine (DPAPI binds to user/machine).
- Export format does not include DPAPI-bound secrets.
- Restoration requires schema compatibility; schema versions are tracked.

## Selective deletion

- Users can delete individual memory records or entire categories.
- Deletion propagates across storage, indexes, cache, summaries, and backups (subject to retention).
- Physical deletion guarantees are limited by storage technology capabilities.

## Mermaid backup and portability workflow

```mermaid
flowchart TD
    subgraph Export["User-controlled export"]
        E1[Memory export JSON/MD/CSV]
        E2[Conversation export]
        E3[Project knowledge export]
    end
    subgraph Backup["Database backup"]
        B1[SQLite file copy]
        B2[WAL sidecar included]
    end
    subgraph Restore["Backup restoration"]
        R1[Schema version check]
        R2[Integrity check]
        R3[Restore file]
    end
    subgraph Migrate["Device migration"]
        M1[Export on source]
        M2[Transfer export file]
        M3[Import on target]
        M4[DPAPI data not portable]
    end
    Export --> Backup
    Backup --> Restore
    Restore --> Migrate
    Export --> Migrate
```

## Related

- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — backup and recovery, encryption.
- [DATA_MODEL.md](DATA_MODEL.md) — deletion_record schema.
- [MEMORY_CONSOLIDATION.md](MEMORY_CONSOLIDATION.md) — deletion propagation.
- [ADR-0053](../../../decisions/ADR-0053.md) — backup and portability decision.