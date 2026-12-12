# Memory Security

**Status: PROPOSED; documentation only; no security controls implemented.**
**Execution mode: documentation only.**

## Purpose

Extend the existing threat model (Phase 02 THREAT_MODEL.md and PERMISSION_MODEL.md) to cover memory-specific threats: unauthorized memory access, cross-user leakage, memory poisoning, prompt injection through stored documents, credential persistence, and more.

## Trust boundaries

| Boundary | Description |
|----------|-------------|
| Memory ingestion | Candidate extraction, classification, privacy check |
| Storage | SQLite databases, WAL files, backups |
| Retrieval | Query execution, result ranking, context assembly |
| Intelligence gateway | Memory fed to Phase 03 context Layer 3 |
| Connector data | Synchronized external information |
| User interfaces | Memory inspection, export, deletion |
| Restricted medical storage | Encrypted domain for medical information |

## Threats and proposed controls

| Threat | Control |
|--------|---------|
| Unauthorized memory access | User-scoped queries; independent permission gate |
| Cross-user memory leakage | User isolation; never reuse across users without authorization |
| Cross-project information leakage | Project-scoped queries; project_id filtering |
| Memory poisoning | Admission validation; duplicate and conflict detection; provenance tracking |
| Prompt injection through stored documents | Treat stored documents as untrusted; sanitize before retrieval |
| Sensitive information extraction | Data minimization; redaction; provider eligibility matrix |
| Credential persistence | Credentials never stored in memory; DPAPI-encrypted credential store only |
| Unauthorized cloud synchronization | No cloud sync in Phase 04; local-first only |
| Malicious connector content | Connector data treated as untrusted; sanitized before storage |
| Backup exposure | Backup encryption where available; user-controlled exports |
| Database theft | Encryption at rest for restricted domain; DPAPI candidate |
| Embedding privacy leakage | Embeddings optional; not required; local inference only |
| Deleted information resurfacing | Deletion propagation across storage, indexes, cache, summaries, backups |

## Data classifications

Public, Internal, Personal, Sensitive, Medical, Credential, Restricted.

## Provider eligibility matrix (memory)

| Data classification | Eligible for memory storage | Eligible for AI provider transmission |
|---------------------|----------------------------|--------------------------------------|
| Public | General memory | Any verified free-tier provider |
| Internal | General memory | Approved free-tier providers |
| Personal | General memory | Approved providers with consent |
| Sensitive | General memory | Local or approved providers only |
| Medical | Restricted memory (encrypted) | MedGemma-approved pathway only; never unapproved free providers |
| Credential | Never in memory; credential store only | Never transmitted |
| Restricted | Restricted memory (encrypted) | Local only; no provider |

## Encryption

- Ordinary SQLite storage is **not** assumed to be encrypted.
- Windows DPAPI is a candidate for encrypting database files or sensitive fields.
- Restricted (medical) memory domain is a candidate for separate encrypted storage.
- DPAPI-protected data is not assumed portable across machines.

## Logging restrictions

- No secrets or sensitive data in logs.
- Audit records are redacted.
- Memory inspection operations are audited without exposing content.

## Mermaid memory security trust boundaries

```mermaid
flowchart TB
    subgraph Untrusted["Untrusted input"]
        Web[Web and repository text]
        MCP[MCP server output]
        Conn[Connector data]
        Docs[Stored documents]
    end
    subgraph Session["User session (trusted boundary)"]
        Core[Mitra Core]
        Gateway[Intelligence gateway]
        Gate{Permission gate}
        Store[(SQLite memory store)]
        Restricted[(Restricted encrypted store)]
    end
    Web --> Core
    MCP --> Core
    Conn --> Core
    Docs --> Core
    Core --> Gate
    Gateway --> Gate
    Gate --> Store
    Gate --> Restricted
    Store --> Gateway
    Restricted --> Gateway
    Gateway --> OS[Windows action]
```

## Related

- [THREAT_MODEL.md](../../security/THREAT_MODEL.md) — Phase 02 threat model.
- [PERMISSION_MODEL.md](../../security/PERMISSION_MODEL.md) — independent permission gate.
- [AI_SECURITY.md](../../intelligence/AI_SECURITY.md) — Phase 03 AI security.
- [RESTRICTED_MEMORY.md](RESTRICTED_MEMORY.md) — restricted medical memory.
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — encryption requirements.
- [ADR-0050](../../../decisions/ADR-0050.md) — sensitive-data isolation decision.