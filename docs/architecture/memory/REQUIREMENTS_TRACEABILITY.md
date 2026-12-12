# Requirements Traceability

**Status: PROPOSED; documentation only.**
**Execution mode: documentation only.**

## Purpose

Define stable requirement identifiers for the Phase 04 memory architecture, mapped to architecture documents, responsible subsystems, visualizations, future implementation milestones, tests, acceptance criteria, and verification status.

## Requirement identifiers

| ID | Product requirement | Architecture doc | Responsible subsystem | Visualization | Milestone | Test | Acceptance criteria | Status |
|----|-------------------|-----------------|----------------------|---------------|-----------|------|-------------------|--------|
| MITRA-MEM-001 | Local-first persistent memory across restarts | MEMORY_TAXONOMY.md | Memory subsystem | Memory hierarchy | M1 | Offline read/write test | Memory survives application restart | PROPOSED |
| MITRA-MEM-002 | User-controlled personalization | PERSONALIZATION.md | Personalization | Personalization lifecycle | M2 | Inspect/correct/delete test | User can inspect, correct, disable, delete preferences | PROPOSED |
| MITRA-MEM-003 | Explicit sensitive-data boundaries | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Isolation test | Restricted memory isolated from general queries | PROPOSED |
| MITRA-MEM-004 | Persistent memory across restarts | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M1 | Restart persistence test | Data survives application restart | PROPOSED |
| MITRA-MEM-005 | Offline access to local memory | OFFLINE_AND_RECOVERY.md | Retrieval | Offline retrieval | M4 | Offline retrieval test | Keyword retrieval works without network | PROPOSED |
| MITRA-MEM-006 | Bounded storage and memory consumption | RESOURCE_MANAGEMENT.md | Resource manager | Resource management | M5 | Memory pressure test | Storage caps enforced under pressure | PROPOSED |
| MITRA-MEM-007 | No mandatory external vector database | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M1 | Dependency check | No external vector DB required | PROPOSED |
| MITRA-MEM-008 | No mandatory cloud embedding service | EMBEDDING_ARCHITECTURE.md | Embedding | Embedding architecture | M2 | Dependency check | No cloud embedding service required | PROPOSED |
| MITRA-MEM-009 | No automatic transmission of private memories | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Privacy test | Private memories never auto-transmitted | PROPOSED |
| MITRA-MEM-010 | User-accessible memory inspection and deletion | MEMORY_CONSOLIDATION.md | Memory subsystem | Deletion propagation | M2 | Delete propagation test | User can inspect and delete memories | PROPOSED |
| MITRA-MEM-011 | Source provenance for retrieved information | DATA_MODEL.md | Retrieval | Retrieval flowchart | M4 | Provenance test | Retrieved results include source provenance | PROPOSED |
| MITRA-MEM-012 | Time-aware memory retrieval | TEMPORAL_MEMORY.md | Memory subsystem | Temporal memory | M3 | Temporal query test | Retrieval respects effective/expiration times | PROPOSED |
| MITRA-MEM-013 | Separation of facts, assumptions, preferences | DATA_MODEL.md | Memory subsystem | Ingestion sequence | M1 | Confidence test | Facts, assumptions, preferences distinguished by confidence | PROPOSED |
| MITRA-MEM-014 | Protection against memory poisoning | MEMORY_INGESTION.md | Memory ingestion | Ingestion sequence | M3 | Poisoning test | Malicious memory candidates rejected | PROPOSED |
| MITRA-MEM-015 | Compatibility with 4 GB RAM profile | RESOURCE_MANAGEMENT.md | Resource manager | Resource management | M5 | 4 GB test | Memory subsystem works on 4 GB device | PROPOSED |
| MITRA-MEM-016 | Independent authorization for actions based on memory | MEMORY_SECURITY.md | Permission gate | Security trust boundaries | M3 | Authorization test | Memory-based actions require gate approval | PROPOSED |
| MITRA-STORE-001 | SQLite as primary local persistence | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M1 | SQLite test | SQLite stores and retrieves memory records | PROPOSED |
| MITRA-STORE-002 | Transaction boundaries for writes | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M1 | Transaction test | Writes are atomic | PROPOSED |
| MITRA-STORE-003 | Concurrent access coordination | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M2 | Concurrency test | Single writer, concurrent readers | PROPOSED |
| MITRA-STORE-004 | WAL mode trade-offs | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M2 | WAL test | WAL mode enabled with checkpoint | PROPOSED |
| MITRA-STORE-005 | Database migrations (schema versions) | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M3 | Migration test | Schema versions tracked; migrations additive | PROPOSED |
| MITRA-STORE-006 | Backup and recovery | BACKUP_AND_PORTABILITY.md | Storage | Backup workflow | M4 | Backup test | Backup/restore works with SQLite files | PROPOSED |
| MITRA-STORE-007 | Corruption detection | STORAGE_ARCHITECTURE.md | Storage | Crash recovery | M4 | Corruption test | integrity_check detects corruption | PROPOSED |
| MITRA-STORE-008 | Storage limits | STORAGE_ARCHITECTURE.md | Storage | Resource management | M5 | Storage cap test | Writes rejected when over cap | PROPOSED |
| MITRA-STORE-009 | Retention policies | MEMORY_TAXONOMY.md | Memory subsystem | Memory lifecycle | M4 | Retention test | TTL-based expiry enforced | PROPOSED |
| MITRA-STORE-010 | Index maintenance | STORAGE_ARCHITECTURE.md | Storage | Storage architecture | M2 | Index test | FTS5 indexes maintained | PROPOSED |
| MITRA-STORE-011 | Encryption requirements | MEMORY_SECURITY.md | Storage | Security trust boundaries | M3 | Encryption test | Restricted domain encrypted (DPAPI candidate) | PROPOSED |
| MITRA-RAG-001 | RAG pipeline defined | RAG_ARCHITECTURE.md | RAG | RAG pipeline | M6 | RAG test | End-to-end RAG pipeline documented | PROPOSED |
| MITRA-RAG-002 | Source ingestion supported | RAG_ARCHITECTURE.md | RAG | RAG pipeline | M6 | Ingestion test | Markdown, TXT, PDF, DOCX ingestion documented | PROPOSED |
| MITRA-RAG-003 | Chunking strategies evaluated | RAG_ARCHITECTURE.md | RAG | RAG pipeline | M6 | Chunking test | Multiple chunking strategies compared | PROPOSED |
| MITRA-RAG-004 | Evidence validation | RAG_ARCHITECTURE.md | RAG | RAG pipeline | M6 | Validation test | Generated responses validated against sources | PROPOSED |
| MITRA-RETR-001 | Exact lookup by ID | MEMORY_RETRIEVAL.md | Retrieval | Retrieval flowchart | M4 | Lookup test | Memory record retrieved by ID | PROPOSED |
| MITRA-RETR-002 | Metadata filtering | MEMORY_RETRIEVAL.md | Retrieval | Retrieval flowchart | M4 | Filter test | Results filtered by category, sensitivity, project | PROPOSED |
| MITRA-RETR-003 | Keyword search (FTS5) | MEMORY_RETRIEVAL.md | Retrieval | Retrieval flowchart | M4 | Search test | FTS5 keyword search returns relevant results | PROPOSED |
| MITRA-RETR-004 | Semantic retrieval (optional) | EMBEDDING_ARCHITECTURE.md | Retrieval | Embedding architecture | M7 | Semantic test | Optional embedding-based retrieval documented | PROPOSED |
| MITRA-RETR-005 | Temporal retrieval | TEMPORAL_MEMORY.md | Retrieval | Temporal memory | M4 | Temporal test | Retrieval as-of given time supported | PROPOSED |
| MITRA-RETR-006 | Project-scoped retrieval | MEMORY_RETRIEVAL.md | Retrieval | Retrieval flowchart | M4 | Project test | Results filtered by project scope | PROPOSED |
| MITRA-RETR-007 | User-scoped retrieval | MEMORY_RETRIEVAL.md | Retrieval | Retrieval flowchart | M4 | User test | Results filtered by user scope | PROPOSED |
| MITRA-RETR-008 | Connector-scoped retrieval | CONNECTOR_KNOWLEDGE.md | Retrieval | Connector knowledge | M4 | Connector test | Results filtered by connector scope | PROPOSED |
| MITRA-EMBED-001 | Embedding candidates evaluated | EMBEDDING_ARCHITECTURE.md | Embedding | Embedding architecture | M7 | Research test | EmbeddingGemma, ONNX, sentence-transformers compared | PROPOSED |
| MITRA-EMBED-002 | Model versioning and re-indexing | EMBEDDING_ARCHITECTURE.md | Embedding | Embedding architecture | M7 | Versioning test | Model changes require re-indexing; migration documented | PROPOSED |
| MITRA-EMBED-003 | No mandatory embeddings | EMBEDDING_ARCHITECTURE.md | Embedding | Embedding architecture | M1 | Dependency test | System works without embeddings | PROPOSED |
| MITRA-PERS-001 | Explicit preferences | PERSONALIZATION.md | Personalization | Personalization lifecycle | M2 | Explicit test | User-stated preferences stored with high confidence | PROPOSED |
| MITRA-PERS-002 | Inferred preferences | PERSONALIZATION.md | Personalization | Personalization lifecycle | M2 | Inferred test | Behavior-derived preferences stored with medium confidence | PROPOSED |
| MITRA-PERS-003 | Precedence and conflict resolution | PERSONALIZATION.md | Personalization | Personalization lifecycle | M2 | Precedence test | Explicit overrides inferred; latest wins | PROPOSED |
| MITRA-PERS-004 | User controls for personalization | PERSONALIZATION.md | Personalization | Personalization lifecycle | M2 | Controls test | User can inspect, correct, disable, delete | PROPOSED |
| MITRA-FORGET-001 | Duplicate consolidation | MEMORY_CONSOLIDATION.md | Consolidation | Consolidation sequence | M5 | Consolidation test | Duplicate records merged | PROPOSED |
| MITRA-FORGET-002 | Conversation summarization | MEMORY_CONSOLIDATION.md | Consolidation | Consolidation sequence | M5 | Summarization test | Older conversations summarized with source refs | PROPOSED |
| MITRA-FORGET-003 | Stale information detection | MEMORY_CONSOLIDATION.md | Consolidation | Consolidation sequence | M5 | Stale test | Expired memories detected and flagged | PROPOSED |
| MITRA-FORGET-004 | Contradiction resolution | TEMPORAL_MEMORY.md | Consolidation | Temporal memory | M3 | Conflict test | Conflicting memories resolved by recency/verification | PROPOSED |
| MITRA-FORGET-005 | Expiration | MEMORY_CONSOLIDATION.md | Consolidation | Consolidation sequence | M5 | Expiry test | Expired memories excluded from retrieval | PROPOSED |
| MITRA-FORGET-006 | User-requested deletion | MEMORY_CONSOLIDATION.md | Consolidation | Deletion propagation | M2 | Delete test | User can delete memories | PROPOSED |
| MITRA-FORGET-007 | Deletion propagation | MEMORY_CONSOLIDATION.md | Consolidation | Deletion propagation | M4 | Propagation test | Deletion propagates to indexes, cache, summaries | PROPOSED |
| MITRA-MEMSEC-001 | Unauthorized memory access prevention | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Access test | Unauthorized access denied | PROPOSED |
| MITRA-MEMSEC-002 | Cross-user memory leakage prevention | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Isolation test | No cross-user data leakage | PROPOSED |
| MITRA-MEMSEC-003 | Memory poisoning protection | MEMORY_INGESTION.md | Memory ingestion | Ingestion sequence | M3 | Poisoning test | Malicious candidates rejected | PROPOSED |
| MITRA-MEMSEC-004 | Prompt injection through documents | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Injection test | Stored documents sanitized before retrieval | PROPOSED |
| MITRA-MEMSEC-005 | Credential persistence prevention | MEMORY_SECURITY.md | Memory security | Security trust boundaries | M3 | Credential test | Credentials never stored in memory | PROPOSED |
| MITRA-MEMSEC-006 | Deleted information non-resurfacing | MEMORY_CONSOLIDATION.md | Consolidation | Deletion propagation | M4 | Resurfacing test | Deleted data does not reappear in results | PROPOSED |
| MITRA-BACKUP-001 | User-controlled memory export | BACKUP_AND_PORTABILITY.md | Backup | Backup workflow | M8 | Export test | Export to JSON/Markdown/CSV works | PROPOSED |
| MITRA-BACKUP-002 | Database backup and restore | BACKUP_AND_PORTABILITY.md | Backup | Backup workflow | M8 | Restore test | SQLite backup/restore works | PROPOSED |
| MITRA-BACKUP-003 | Device migration | BACKUP_AND_PORTABILITY.md | Backup | Backup workflow | M8 | Migration test | Export/import between machines documented | PROPOSED |
| MITRA-BACKUP-004 | Selective data deletion | MEMORY_CONSOLIDATION.md | Memory subsystem | Deletion propagation | M2 | Selective delete test | Individual memories/categories deletable | PROPOSED |
| MITRA-BACKUP-005 | Sensitive data protection in exports | BACKUP_AND_PORTABILITY.md | Backup | Backup workflow | M8 | Export security test | Sensitive data redacted in exports | PROPOSED |

## Verification status

All requirements are PROPOSED — none are implemented or tested against runtime behavior. Verification status will change only after owner-authorized implementation.

## Related

- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — memory categories.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — SQLite storage design.
- [DATA_MODEL.md](DATA_MODEL.md) — conceptual schemas.
- [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) — future implementation ordering M1–M8.