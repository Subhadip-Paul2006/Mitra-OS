# Memory Taxonomy

**Status: PROPOSED; documentation only; no memory subsystem implemented.**
**Execution mode: documentation only.**

## Purpose

Define the memory categories Mitra OS must support across sessions, with purpose, storage mechanism, retention, retrieval, update, deletion, privacy classification, resource requirements, and offline availability for each.

## Memory categories

| # | Category | Purpose | Storage mechanism | Retention | Retrieval conditions | Update conditions | Deletion behavior | Privacy | Resource | Offline |
|---|----------|---------|-------------------|-----------|---------------------|-------------------|-------------------|---------|----------|---------|
| 1 | Working memory | Temporary information for an active task | In-memory bounded queue | Task lifetime | During active task only | On task state change | Discarded on task end | Internal | Low | Yes (session) |
| 2 | Short-term memory | Recent conversation and execution context | SQLite + bounded context window | Configurable TTL (days) | Recent-turn lookup | On each conversation turn | TTL-based expiry | Personal | Low | Yes |
| 3 | Episodic memory | Historical interactions, completed tasks | SQLite | Configurable (months) | Temporal, task-scoped, user-scoped | On task completion | Archive then delete | Personal | Medium | Yes |
| 4 | Semantic memory | User facts, preferences, concepts | SQLite + optional FTS5 | Indefinite until deleted | Keyword, metadata, semantic | On explicit user instruction or confirmed inference | User-requested delete | Personal | Medium | Yes |
| 5 | Procedural memory | Reusable workflows, commands, skills | SQLite | Indefinite until deprecated | Capability match, project-scoped | On learned pattern validation | Deprecation then remove | Internal | Low | Yes |
| 6 | Prospective memory | Future intentions, reminders, deadlines | SQLite | Until deadline or cancellation | Time-triggered, user-scoped | On reminder creation/completion | On completion or cancellation | Personal | Low | Yes |
| 7 | Project memory | Project architecture, decisions, history | SQLite + repository-native files | Indefinite (project lifetime) | Project-scoped, repository-scoped | On project decision or milestone | Project-archived then delete | Internal | Medium | Yes |
| 8 | Connector memory | Synchronized application info and metadata | SQLite | Until connector revocation | Connector-scoped, metadata-filtered | On sync cycle | On revocation or delete propagation | Personal/Sensitive | Medium | Partial (cached) |
| 9 | Restricted memory | Medical information, sensitive records | Encrypted SQLite domain | Until explicit deletion or retention | Restricted retrieval, audited | On explicit user instruction | User-requested delete with audit | Medical/Restricted | Medium | Yes |

### Working memory

- **Purpose:** Holds temporary information required for an active task (e.g., in-flight tool arguments, intermediate results).
- **Storage:** In-memory bounded queue, not persisted to disk.
- **Retention:** Task lifetime only; discarded when the task ends.
- **Retrieval:** During active task only, by task ID.
- **Update:** On task state change.
- **Deletion:** Discarded on task completion, cancellation, or failure.
- **Privacy:** Internal.
- **Resource:** Low (bounded queue).
- **Offline:** Yes (session only).

### Short-term memory

- **Purpose:** Recent conversation and execution context for the current session.
- **Storage:** SQLite + bounded context window (Phase 03 context layers L0–L3).
- **Retention:** Configurable TTL (default: days).
- **Retrieval:** Recent-turn lookup, session-scoped.
- **Update:** On each conversation turn.
- **Deletion:** TTL-based expiry; oldest turns dropped when over budget.
- **Privacy:** Personal.
- **Resource:** Low.
- **Offline:** Yes.

### Episodic memory

- **Purpose:** Historical interactions, experiences, and completed tasks.
- **Storage:** SQLite with task checkpoints and conversation records.
- **Retention:** Configurable (default: months).
- **Retrieval:** Temporal, task-scoped, user-scoped.
- **Update:** On task completion or conversation end.
- **Deletion:** Archive then delete after retention period.
- **Privacy:** Personal.
- **Resource:** Medium.
- **Offline:** Yes.

### Semantic memory

- **Purpose:** User facts, preferences, concepts, and accumulated knowledge.
- **Storage:** SQLite with optional FTS5 full-text index; optional embeddings (not required).
- **Retention:** Indefinite until explicitly deleted.
- **Retrieval:** Keyword, metadata filtering, optional semantic similarity.
- **Update:** On explicit user instruction or high-confidence inference (never automatic promotion of assumptions).
- **Deletion:** User-requested deletion with provenance tracking.
- **Privacy:** Personal.
- **Resource:** Medium.
- **Offline:** Yes.

### Procedural memory

- **Purpose:** Reusable workflows, commands, skills, and learned execution patterns.
- **Storage:** SQLite.
- **Retention:** Indefinite until deprecated.
- **Retrieval:** Capability match, project-scoped.
- **Update:** On learned pattern validation.
- **Deletion:** Deprecation then removal.
- **Privacy:** Internal.
- **Resource:** Low.
- **Offline:** Yes.

### Prospective memory

- **Purpose:** Future intentions, reminders, deadlines, and unfinished commitments.
- **Storage:** SQLite.
- **Retention:** Until deadline, completion, or cancellation.
- **Retrieval:** Time-triggered, user-scoped.
- **Update:** On reminder creation, completion, or cancellation.
- **Deletion:** On completion or cancellation.
- **Privacy:** Personal.
- **Resource:** Low.
- **Offline:** Yes.

### Project memory

- **Purpose:** Project-specific architecture, decisions, requirements, and development history.
- **Storage:** SQLite + repository-native files (e.g., AGENTS.md, CLAUDE.md).
- **Retention:** Indefinite for project lifetime.
- **Retrieval:** Project-scoped, repository-scoped.
- **Update:** On project decision or milestone.
- **Deletion:** Project-archived then deleted.
- **Privacy:** Internal.
- **Resource:** Medium.
- **Offline:** Yes.

### Connector memory

- **Purpose:** Previously synchronized application information and metadata.
- **Storage:** SQLite with connector-scoped isolation.
- **Retention:** Until connector revocation or data staleness.
- **Retrieval:** Connector-scoped, metadata-filtered.
- **Update:** On sync cycle.
- **Deletion:** On revocation or deletion propagation from source.
- **Privacy:** Personal/Sensitive (depends on source).
- **Resource:** Medium.
- **Offline:** Partial (cached only; no new sync without network).

### Restricted memory

- **Purpose:** Medical information, sensitive records, and other protected data.
- **Storage:** Encrypted SQLite storage domain (separate from general memory).
- **Retention:** Until explicit deletion or retention period.
- **Retrieval:** Restricted retrieval, access audited.
- **Update:** On explicit user instruction only.
- **Deletion:** User-requested deletion with audit record.
- **Privacy:** Medical/Restricted.
- **Resource:** Medium.
- **Offline:** Yes.

## Memory hierarchy diagram

```mermaid
flowchart TB
    subgraph Restricted["Restricted memory (encrypted domain)"]
        RM[Medical / sensitive records]
    end
    subgraph General["General memory (SQLite)"]
        WM[Working memory]
        STM[Short-term memory]
        EM[Episodic memory]
        SM[Semantic memory]
        PM[Procedural memory]
        PRM[Prospective memory]
        PJM[Project memory]
        CM[Connector memory]
    end
    Restricted -.->|isolated domain| General
    WM -->|task lifetime| STM
    STM -->|TTL expiry| EM
    EM -->|summarize| SM
    SM -->|learned patterns| PM
    PM -->|future intentions| PRM
    PRM -->|project scope| PJM
    PJM -->|connector data| CM
```

## Memory lifecycle diagram

```mermaid
flowchart TD
    Candidate[Memory candidate] --> Extract[Extract candidate]
    Extract --> Classify[Classify category]
    Classify --> Privacy{Privacy check}
    Privacy -- Restricted --> RM[Route to restricted memory]
    Privacy -- General --> GM[Route to general memory]
    Privacy -- Blocked --> Drop[Reject candidate]
    GM --> Evidence[Validate evidence]
    Evidence --> Dup[Duplicate detection]
    Dup --> Conflict{Conflict?}
    Conflict -- Yes --> Resolve[Conflict resolution]
    Conflict -- No --> Auth[Authorization gate]
    Resolve --> Auth
    Auth -- Approved --> Persist[Persist to SQLite]
    Auth -- Denied --> Drop
    Persist --> Retrieve[Available for retrieval]
    Retrieve --> Consolidate[Background consolidation]
    Consolidate --> Expire{Expired?}
    Expire -- Yes --> Delete[User-requested or TTL deletion]
    Expire -- No --> Retain[Retain per policy]
    Delete --> Propagate[Propagate to indexes, cache, backup]
```

## Memory invariants

1. Local-first memory storage — no mandatory cloud sync.
2. User-controlled personalization — user can inspect, correct, disable, delete.
3. Explicit sensitive-data boundaries — restricted memory isolated from general memory.
4. Persistent memory across application restarts — SQLite durable storage.
5. Offline access to locally stored information.
6. Bounded storage and memory consumption — TTL, LRU, storage caps.
7. No mandatory external vector database.
8. No mandatory cloud embedding service.
9. No automatic transmission of private memories.
10. User-accessible memory inspection and deletion.
11. Source provenance for retrieved information.
12. Time-aware memory retrieval — creation, observation, effective, expiration times.
13. Separation of facts, assumptions, and preferences — confidence levels.
14. Protection against memory poisoning — admission validation, duplicate detection.
15. Compatibility with 4 GB RAM profile — lazy init, bounded queues.
16. Independent authorization for actions based on remembered information.

## Related

- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — SQLite storage design.
- [DATA_MODEL.md](DATA_MODEL.md) — conceptual schemas.
- [MEMORY_INGESTION.md](MEMORY_INGESTION.md) — admission pipeline.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — privacy and security controls.
- [RESTRICTED_MEMORY.md](RESTRICTED_MEMORY.md) — medical memory boundaries.
- [CONTEXT_MANAGEMENT.md](../../intelligence/CONTEXT_MANAGEMENT.md) — Phase 03 context layers L0–L5.
- [INTELLIGENCE_CACHING.md](../../intelligence/INTELLIGENCE_CACHING.md) — Phase 03 caching policies.