# Memory Ingestion

**Status: PROPOSED; documentation only; no ingestion pipeline implemented.**
**Execution mode: documentation only.**

## Purpose

Define how Mitra decides what to remember. The memory admission pipeline evaluates memory candidates from explicit user instructions, conversation history, repeated preferences, project decisions, completed tasks, authorized connector data, and user-provided documents.

## Memory admission pipeline

```
Candidate extraction → Classification → Privacy check → Evidence validation → Duplicate detection → Conflict detection → Authorization → Persistence
```

Each stage is a gate; failure at any stage prevents persistence.

## Candidate sources

| Source | Description | Example |
|--------|-------------|---------|
| Explicit user instructions | User explicitly asks Mitra to remember something | "Remember that I prefer dark mode" |
| Conversation history | Recent turns that may contain facts or preferences | User mentions their timezone |
| Repeated preferences | Same preference stated across multiple sessions | Always summarize meetings in bullet points |
| Project decisions | Architecture or implementation decisions | Project uses SQLite, not Postgres |
| Completed tasks | Finished tasks with outcomes | Task "refactor login" completed |
| Authorized connector data | Synchronized application information | Calendar event metadata |
| User-provided documents | Documents the user shares with Mitra | Project requirements document |

## Pipeline stages

### 1. Candidate extraction

Extract potential memory facts from the candidate source. Each candidate includes the raw statement, source type, and source provenance.

### 2. Classification

Classify the candidate into a memory category (working, short-term, episodic, semantic, procedural, prospective, project, connector, restricted) and a sensitivity classification (Public, Internal, Personal, Sensitive, Medical, Credential, Restricted).

### 3. Privacy check

Verify the candidate can be stored in the target memory domain. Credentials and restricted medical data are never stored in general memory. Sensitive data routes to restricted memory or is rejected.

### 4. Evidence validation

Verify the candidate has supporting evidence. Model-generated assumptions are flagged as low confidence and are not auto-promoted to trusted user facts. Explicitly stated user facts have higher confidence.

### 5. Duplicate detection

Check whether an equivalent memory record already exists. Duplicate candidates are merged or rejected, not stored twice.

### 6. Conflict detection

Check whether the candidate contradicts an existing memory record. Conflicts are flagged for temporal resolution (see TEMPORAL_MEMORY.md) or user clarification.

### 7. Authorization

The independent permission gate authorizes persistence. The memory subsystem cannot self-authorize. Consequential writes need scoped user authorization.

### 8. Persistence

Write the validated, authorized memory record to SQLite with provenance, confidence, and temporal fields.

## Confidence and provenance

- **Explicitly stated facts:** High confidence, source is the user's direct statement.
- **Inferred preferences:** Medium confidence, derived from repeated behavior.
- **Temporary assumptions:** Low confidence, session-scoped, not persisted unless confirmed.
- **Unverified claims:** Low confidence, flagged for verification before use.
- **Sensitive information:** Stored in restricted memory only, access audited.

Model-generated assumptions start with low confidence and are never auto-promoted to trusted user facts. Confidence can be increased over time through repeated confirmation.

## Mermaid ingestion sequence

```mermaid
sequenceDiagram
    participant U as User
    participant CE as Candidate extraction
    participant CL as Classification
    participant PC as Privacy check
    participant EV as Evidence validation
    participant DD as Duplicate detection
    participant CD as Conflict detection
    participant PG[Permission gate]
    participant SQ[SQLite store]
    U->>CE: memory candidate
    CE->>CL: classify category & sensitivity
    CL->>PC: route by classification
    PC-->>CL: restricted / general / blocked
    PC->>EV: validate evidence
    EV->>DD: check duplicates
    DD-->>EV: duplicate / unique
    EV->>CD: check conflicts
    CD-->>EV: conflict / no conflict
    EV->>PG: authorize persistence
    PG-->>EV: approved / denied
    PG->>SQ: write memory record
    SQ-->>PG: persisted
    PG-->>U: confirmation
```

## Related

- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — memory categories and sensitivity.
- [DATA_MODEL.md](DATA_MODEL.md) — memory_record, memory_evidence, memory_revision schemas.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — SQLite persistence.
- [TEMPORAL_MEMORY.md](TEMPORAL_MEMORY.md) — conflict resolution.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — sensitive-data handling.
- [PERMISSION_MODEL.md](../../security/PERMISSION_MODEL.md) — independent permission gate.