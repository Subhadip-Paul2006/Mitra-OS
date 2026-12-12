# Memory Retrieval

**Status: PROPOSED; documentation only; no retrieval implemented.**
**Execution mode: documentation only.**

## Purpose

Define retrieval mechanisms for the memory subsystem: exact lookup, metadata filtering, keyword search, full-text search, temporal retrieval, project-scoped retrieval, user-scoped retrieval, and connector-scoped retrieval.

## Retrieval mechanisms

| Mechanism | Description | Technology |
|-----------|-------------|------------|
| Exact lookup | Retrieve a memory record by ID | SQLite primary key |
| Metadata filtering | Filter by category, sensitivity, project, time range | SQLite WHERE clause |
| Keyword search | Search memory content by keywords | SQLite FTS5 (BM25) |
| Full-text search | Search across memory and document content | SQLite FTS5 |
| Semantic retrieval | Search by meaning via embeddings | Optional (ADR-0046) |
| Temporal retrieval | Retrieve as known at a given time | Temporal fields |
| Project-scoped retrieval | Retrieve within a project scope | project_id filter |
| User-scoped retrieval | Retrieve within a user scope | user_id filter |
| Connector-scoped retrieval | Retrieve within a connector scope | connector_name filter |

## Retrieval pipeline

1. Receive retrieval request with query, scope, and filters.
2. Apply hard privacy and authorization filters before relevance ranking.
3. Execute keyword search (FTS5) or exact lookup.
4. Optionally execute semantic retrieval (if embeddings enabled).
5. Rank results by relevance score and freshness score.
6. Apply context budget: limit candidate count.
7. Deduplicate results across mechanisms.
8. Resolve conflicts using temporal fields.
9. Return results with source provenance.

## Hard privacy and authorization filters

Before any relevance ranking:

- User scope: only memories belonging to the requesting user.
- Sensitivity: restricted medical/credential memories require separate authorization.
- Connector scope: connector memory only if connector access is not revoked.
- Project scope: project memory only if user has access to the project.

## Relevance scoring

- Keyword match score (FTS5 BM25).
- Recency boost: more recent memories score higher.
- Confidence boost: higher-confidence memories score higher.
- Source reliability: explicit user facts score higher than inferred preferences.

## Freshness scoring

- Creation time and last verification time contribute to freshness.
- Expired memories (past expiration_time) are excluded.
- Stale memories may be deprioritized but not removed.

## Retrieval candidate limits

- Maximum candidates per retrieval (proposed: 20 for 4 GB profile).
- Context budget limits total tokens returned.
- Deduplication removes near-duplicate results.

## Conflict handling

When multiple memory records conflict:

- Prefer the record with the most recent effective_time.
- Prefer the record with the highest confidence.
- Prefer explicitly stated facts over inferred preferences.
- If unresolved, flag for user clarification (see TEMPORAL_MEMORY.md).

## Mermaid retrieval flowchart

```mermaid
flowchart TD
    Req[Retrieval request] --> Scope[Apply user scope filter]
    Scope --> Sens{Privacy & authorization}
    Sens -- Blocked --> Deny[Return empty / denied]
    Sens -- Allowed --> Exec[Execute keyword search FTS5]
    Exec --> Rank[Rank by relevance + freshness]
    Rank --> Limit[Apply context budget limit]
    Limit --> Dedup[Deduplicate results]
    Dedup --> Conflict{Conflicts?}
    Conflict -- Yes --> Resolve[Temporal resolution]
    Conflict -- No --> Return[Return results with provenance]
    Resolve --> Return
```

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — memory_record, retrieval_record schemas.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — FTS5 and indexes.
- [TEMPORAL_MEMORY.md](TEMPORAL_MEMORY.md) — temporal fields and conflict resolution.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — privacy boundaries.
- [CONTEXT_INTEGRATION.md](CONTEXT_INTEGRATION.md) — retrieval feeds context Layer 3.