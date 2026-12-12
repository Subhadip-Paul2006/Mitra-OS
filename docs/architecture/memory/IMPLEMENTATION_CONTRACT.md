# Implementation Contract

**Status: PROPOSED; documentation only; no code implemented.**
**Execution mode: documentation only.**
**All code examples are illustrative Rust interfaces inside Markdown only.**

## Purpose

Define the future implementation contract for the Phase 04 memory architecture: module boundaries, illustrative Rust traits, conceptual database schemas, memory admission contracts, retrieval contracts, RAG contracts, personalization contracts, deletion semantics, context integration, privacy invariants, resource limits, error handling, required tests, required benchmarks, and implementation ordering.

## Implementation ordering (M1–M8)

| Milestone | Scope | Depends on |
|-----------|-------|------------|
| M1 | Memory taxonomy + SQLite storage core | Phase 03 context engine |
| M2 | Memory ingestion pipeline | M1 |
| M3 | Memory retrieval (FTS5 keyword-first) | M1, M2 |
| M4 | Temporal memory + conflict resolution | M2, M3 |
| M5 | Memory consolidation + deletion | M3, M4 |
| M6 | RAG pipeline (optional) | M3 |
| M7 | Optional embeddings | M6 |
| M8 | Backup, export, portability | M1, M5 |

## Proposed module boundaries

| Module | Responsibility |
|--------|---------------|
| `mitra-memory-core` | Memory taxonomy, admission pipeline, storage coordination |
| `mitra-memory-store` | SQLite database access, transactions, WAL, migrations |
| `mitra-memory-retrieval` | FTS5 keyword search, metadata filtering, temporal retrieval |
| `mitra-memory-ingestion` | Candidate extraction, classification, evidence validation |
| `mitra-memory-consolidation` | Background consolidation, deletion propagation |
| `mitra-memory-rag` | RAG pipeline, document chunking, indexing |
| `mitra-memory-embedding` | Optional embedding model loading and inference |
| `mitra-memory-personalization` | Preference storage, precedence, user controls |
| `mitra-memory-restricted` | Restricted (medical) memory domain, encryption |
| `mitra-memory-context` | Phase 03 context Layer 3 integration |
| `mitra-memory-backup` | Backup, export, import, portability |

## Illustrative Rust traits (inside Markdown only)

```rust
/// Memory admission pipeline — each stage is a gate.
pub trait MemoryAdmission {
    type Error;
    
    /// Extract memory candidates from a source.
    fn extract_candidates(&self, source: MemorySource) -> Result<Vec<MemoryCandidate>, Self::Error>;
    
    /// Classify a candidate into category and sensitivity.
    fn classify(&self, candidate: &MemoryCandidate) -> Result<Classification, Self::Error>;
    
    /// Privacy check: can this candidate be stored in the target domain?
    fn check_privacy(&self, candidate: &MemoryCandidate, domain: StorageDomain) -> Result<PrivacyDecision, Self::Error>;
    
    /// Validate supporting evidence for the candidate.
    fn validate_evidence(&self, candidate: &MemoryCandidate) -> Result<EvidenceValidation, Self::Error>;
    
    /// Detect duplicate memory records.
    fn detect_duplicates(&self, candidate: &MemoryCandidate) -> Result<DuplicateResult, Self::Error>;
    
    /// Detect conflicts with existing memories.
    fn detect_conflicts(&self, candidate: &MemoryCandidate) -> Result<ConflictResult, Self::Error>;
    
    /// Authorize persistence via independent permission gate.
    fn authorize_persistence(&self, candidate: &MemoryCandidate) -> Result<AuthorizationReceipt, Self::Error>;
    
    /// Persist the validated, authorized memory record.
    fn persist(&self, record: MemoryRecord) -> Result<MemoryId, Self::Error>;
}

/// Memory retrieval with privacy filtering before ranking.
pub trait MemoryRetrieval {
    type Error;
    
    /// Exact lookup by memory ID.
    fn lookup_by_id(&self, id: MemoryId) -> Result<Option<MemoryRecord>, Self::Error>;
    
    /// Keyword search via FTS5 with scope filters.
    fn keyword_search(&self, query: &str, scope: RetrievalScope) -> Result<Vec<RetrievedMemory>, Self::Error>;
    
    /// Temporal retrieval: memories as known at a given time.
    fn temporal_search(&self, query: &str, as_of: Timestamp, scope: RetrievalScope) -> Result<Vec<RetrievedMemory>, Self::Error>;
    
    /// Apply privacy and authorization filters before ranking.
    fn apply_privacy_filters(&self, results: Vec<RetrievedMemory>, user: UserId) -> Result<Vec<RetrievedMemory>, Self::Error>;
}

/// Consolidation and deletion with propagation.
pub trait MemoryConsolidation {
    type Error;
    
    /// Run background consolidation (duplicates, summarization, expiration).
    fn consolidate(&self) -> Result<ConsolidationReport, Self::Error>;
    
    /// Delete a memory record with propagation.
    fn delete_with_propagation(&self, id: MemoryId) -> Result<DeletionReceipt, Self::Error>;
}

/// Context integration with Phase 03 intelligence.
pub trait MemoryContext {
    type Error;
    
    /// Retrieve relevant context for Layer 3 of the Phase 03 context engine.
    fn retrieve_context(&self, request: ContextRequest, budget: TokenBudget) -> Result<ContextLayer, Self::Error>;
}
```

## Conceptual database schemas (see DATA_MODEL.md)

All schemas from DATA_MODEL.md are conceptual: user_profile, preference, conversation, message, memory_record, memory_evidence, memory_revision, knowledge_source, document, document_chunk, embedding_reference, retrieval_record, project_context, task_checkpoint, connector_sync_meta, retention_policy, deletion_record.

## Memory admission contracts

1. Every memory candidate passes all 8 pipeline stages or is rejected.
2. Model-generated assumptions start with low confidence; never auto-promoted to trusted facts.
3. Credentials are never stored in memory; rejected at privacy check.
4. Medical data routes to restricted memory only; never to general memory.
5. Duplicates are merged or rejected, not stored twice.
6. Conflicts are resolved temporally or flagged for user clarification.
7. Persistence requires independent permission gate authorization.

## Retrieval contracts

1. Hard privacy and authorization filters applied before relevance ranking.
2. User scope enforced on every query.
3. Restricted memory requires separate authorization.
4. Maximum retrieval candidates enforced per profile (20 for 4 GB).
5. Results include source provenance.
6. Expired memories excluded from results.
7. Conflicts resolved by recency/verification or flagged for clarification.

## RAG contracts

1. Not every document requires embeddings; keyword-first via FTS5 is baseline.
2. Chunking strategies: fixed-size, heading-aware, semantic, sliding-window evaluated.
3. Generated responses validated against source evidence.
4. Citations with source provenance returned.
5. Hallucinated claims flagged or removed.

## Personalization contracts

1. Explicit user instructions override inferred preferences.
2. Project-specific preferences override global within project scope.
3. Users can inspect, correct, disable, delete preferences.
4. Disabling personalization does not delete memory.
5. Latest explicit instruction wins at same scope.

## Deletion semantics

1. Deletion removes from primary storage (SQLite).
2. Deletion propagates to FTS5 index, vector index (if enabled), cached responses, derived summaries.
3. Deletion record created with audit (redacted).
4. Physical deletion guarantees limited by storage technology.
5. Backups subject to documented retention.

## Context integration contracts

1. Memory feeds Phase 03 context Layer 3 only.
2. Layer 0 (safety instructions) never removed or compressed.
3. Minimum relevant memory retrieved; not complete database.
4. Privacy filtering before provider transmission.
5. Source provenance preserved in context.

## Privacy invariants

1. Local-first storage; no cloud sync in Phase 04.
2. User-controlled inspection and deletion.
3. Sensitive data isolated (restricted memory domain).
4. No automatic transmission of private memories.
5. Model output treated as untrusted; sanitized before storage.
6. Credentials never in memory; credential store only.
7. Access to restricted memory audited (redacted).

## Resource limits (UNBENCHMARKED)

| Limit | 4 GB (Ultra Lite) | 8 GB (Balanced) | 16 GB+ (Performance) |
|-------|-------------------|-----------------|---------------------|
| Database cache | 64 MB | 256 MB | 512 MB |
| Max retrieval candidates | 20 | 50 | 100 |
| Embedding model | Not loaded | On-demand | On-demand |
| Ingestion concurrency | 1 | 2 | 4 |
| Consolidation | On idle | Scheduled | Scheduled + idle |

## Error handling

- All memory operations return `Result<T, MemoryError>`.
- `MemoryError` variants: `AdmissionRejected`, `PrivacyBlocked`, `Unauthorized`, `StorageFull`, `CorruptionDetected`, `NotFound`, `ConflictUnresolved`, `ResourceExhausted`.
- Partial writes are rolled back via SQLite transactions.
- Corruption enters read-only degraded mode with user alert.

## Required tests

- Offline read/write persistence test.
- User inspect/correct/delete preference test.
- Restricted memory isolation test.
- Restart persistence test.
- Offline keyword retrieval test.
- Memory pressure/storage cap test.
- No external vector DB dependency check.
- No cloud embedding service dependency check.
- Private memory non-transmission test.
- Delete propagation test (indexes, cache, summaries).
- Source provenance test on retrieved results.
- Temporal query test (effective/expiration times).
- Confidence distinction test (facts vs assumptions vs preferences).
- Memory poisoning test (malicious candidates rejected).
- 4 GB device compatibility test.
- Memory-based action authorization test.
- SQLite atomic write test.
- Concurrent read/single write test.
- WAL checkpoint test.
- Migration additive test.
- Backup/restore test.
- Corruption detection test (`integrity_check`).
- FTS5 index maintenance test.
- Encryption at rest test (restricted domain).
- RAG end-to-end test (optional).
- Embedding candidate comparison test (optional).
- Explicit vs inferred preference test.
- Precedence resolution test.
- Duplicate consolidation test.
- Conversation summarization test.
- Stale information detection test.
- Conflict resolution test.
- Expiration test.
- Unauthorized access denial test.
- Cross-user isolation test.
- Credential non-persistence test.
- Deletion non-resurfacing test.
- Memory export test (JSON/Markdown/CSV).
- Selective deletion test.

## Required benchmarks (UNBENCHMARKED — placeholder only)

- Memory write latency (target: < 10 ms on 4 GB device).
- Memory retrieval latency (target: < 50 ms for keyword search).
- Database size growth rate.
- FTS5 index size per 1000 documents.
- Memory consumption under load (4 GB device).
- Consolidation time (background, on idle).
- Backup time per 100 MB of memory data.

All benchmarks are unbenchmarked placeholders pending validation on target hardware.

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — conceptual schemas.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — SQLite storage design.
- [MEMORY_INGESTION.md](MEMORY_INGESTION.md) — admission pipeline.
- [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) — retrieval contracts.
- [RAG_ARCHITECTURE.md](RAG_ARCHITECTURE.md) — RAG contracts.
- [PERSONALIZATION.md](PERSONALIZATION.md) — personalization contracts.
- [MEMORY_CONSOLIDATION.md](MEMORY_CONSOLIDATION.md) — deletion semantics.
- [CONTEXT_INTEGRATION.md](CONTEXT_INTEGRATION.md) — context integration.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — privacy invariants.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource limits.
- [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) — requirement IDs mapped to milestones.