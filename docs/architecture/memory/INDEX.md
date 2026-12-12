# Phase 04 Memory Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

This directory documents the proposed memory and knowledge architecture for Mitra OS: memory taxonomy, persistent storage, conceptual data model, memory ingestion, retrieval, RAG pipeline, embedding options, personalization, consolidation, temporal memory, context integration, connector knowledge, project memory, privacy and security, restricted medical memory, resource management, offline and recovery, backup and portability, execution scenarios, requirements traceability, and implementation contract.

## How to read

- Start with [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) for the 13 memory categories.
- Read [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) for SQLite storage design and alternatives evaluation.
- Read [DATA_MODEL.md](DATA_MODEL.md) for conceptual schemas.
- Read [MEMORY_INGESTION.md](MEMORY_INGESTION.md) for the memory admission pipeline.
- Read [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) for retrieval mechanisms.
- Read [RAG_ARCHITECTURE.md](RAG_ARCHITECTURE.md) for Retrieval-Augmented Generation.
- Read [EMBEDDING_ARCHITECTURE.md](EMBEDDING_ARCHITECTURE.md) for embedding technology evaluation.
- Read [PERSONALIZATION.md](PERSONALIZATION.md) for user adaptation.
- Read [MEMORY_CONSOLIDATION.md](MEMORY_CONSOLIDATION.md) for background maintenance.
- Read [TEMPORAL_MEMORY.md](TEMPORAL_MEMORY.md) for time-aware memory.
- Read [CONTEXT_INTEGRATION.md](CONTEXT_INTEGRATION.md) for Phase 03 integration.
- Read [CONNECTOR_KNOWLEDGE.md](CONNECTOR_KNOWLEDGE.md) for connector integration boundaries.
- Read [PROJECT_MEMORY.md](PROJECT_MEMORY.md) for project/coding context.
- Read [MEMORY_SECURITY.md](MEMORY_SECURITY.md) for privacy and security controls.
- Read [RESTRICTED_MEMORY.md](RESTRICTED_MEMORY.md) for medical memory boundaries.
- Read [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) for memory profiles.
- Read [OFFLINE_AND_RECOVERY.md](OFFLINE_AND_RECOVERY.md) for offline/recovery behavior.
- Read [BACKUP_AND_PORTABILITY.md](BACKUP_AND_PORTABILITY.md) for export/restore.
- Read [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) for 14 end-to-end scenarios.
- Read [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) for MITRA-* requirement IDs.
- Read [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) for the future implementation contract.

## Companion documents

- [ADRs](../../decisions/INDEX.md) — Phase 04 ADRs (ADR-0042 through ADR-0053, PROPOSED).
- [Visual index](../visuals/phase-04/INDEX.md) — Mermaid diagrams and Archify artifacts.
- [Requirements matrix](../../requirements/) — requirement traceability.
- [Phase 04 handover](../../handovers/PHASE_04_HANDOVER.md) — final status and outstanding decisions.
- [Phase 03 intelligence architecture](../intelligence/INDEX.md) — context layers L0–L5 that memory feeds.

## Boundaries

Every component described here is a proposed contract, not implemented code. The system must:

- Store memory locally first; no mandatory external vector database or cloud embedding service.
- Never automatically transmit private memories.
- Never assume SQLite storage is encrypted; evaluate DPAPI and appropriate encryption.
- Treat model-generated assumptions as unverified, not trusted user facts.
- Fail closed when authorization cannot be established.
- Respect the 4 GB RAM profile: no permanently loaded embedding model, lazy initialization, bounded queues.

Local-first, zero-cost, and 4 GB constraints from the [engineering constitution](../../../AGENTS.md) apply throughout.