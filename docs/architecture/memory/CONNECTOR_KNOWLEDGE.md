# Connector Knowledge Integration

**Status: PROPOSED; documentation only; no connector integration implemented.**
**Execution mode: documentation only.**
**Detailed connector implementation remains reserved for Phase 06.**

## Purpose

Define future integration boundaries for connector-synchronized information: Google Calendar, Gmail, Google Drive, GitHub, Slack, Telegram, Notepad, local files, Obsidian, browser research.

## Information categories

| Category | Description | Retention |
|----------|-------------|-----------|
| Locally authored information | Created by the user in Mitra | Indefinite until deleted |
| Synchronized external information | From connectors (Calendar, Drive, etc.) | Until connector revocation |
| Cached information | Cached copies of external data | Until stale or revoked |
| Temporary connector results | Query results, not stored | Session lifetime |
| Permanently retained memories | User-approved memories from connector data | Indefinite until deleted |

## Connector access constraints

Connector access must not automatically grant unrestricted permanent memory retention:

- Synchronized data is tagged with source identifier and sync timestamp.
- Access permissions are recorded per connector.
- Revocation triggers deletion propagation (see MEMORY_CONSOLIDATION.md).
- Cached data is not permanently retained unless explicitly approved as memory.
- Offline availability is partial: cached data available without network; no new sync.

## Connector metadata

| Field | Description |
|-------|-------------|
| connector_name | Connector identifier (e.g., "google-calendar") |
| source_id | External source identifier |
| sync_timestamp | Last synchronization time |
| access_permissions | Granted permissions |
| data_freshness | fresh \| stale \| unknown |
| is_revoked | Whether access is revoked |

## Integration with memory taxonomy

Connector data maps to the connector memory category (see MEMORY_TAXONOMY.md). Connector memory is stored in SQLite with connector-scoped isolation. Retrieval is connector-scoped and metadata-filtered.

## Mermaid connector knowledge diagram

```mermaid
flowchart TD
    subgraph External["External connectors"]
        GC[Google Calendar]
        GD[Google Drive]
        GH[GitHub]
        SL[Slack]
        TG[Telegram]
        LF[Local files]
        OB[Obsidian]
    end
    subgraph Sync["Synchronization layer (conceptual)"]
        ST[Sync timestamp]
        AP[Access permissions]
        DF[Data freshness]
    end
    subgraph Memory["Connector memory (SQLite)"]
        CM[Connector-scoped records]
    end
    External --> Sync
    Sync --> CM
    CM -->|revocation| Delete[Deletion propagation]
```

## Related

- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — connector memory category.
- [DATA_MODEL.md](DATA_MODEL.md) — connector_sync_meta schema.
- [MEMORY_CONSOLIDATION.md](MEMORY_CONSOLIDATION.md) — deletion propagation on revocation.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — connector data as untrusted.
- [ADR-0007](../../../decisions/ADR-0007.md) — native connectors and MCP (Phase 02).