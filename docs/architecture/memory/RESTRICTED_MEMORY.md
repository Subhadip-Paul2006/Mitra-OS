# Restricted Medical Memory

**Status: PROPOSED; documentation only; no restricted memory implemented.**
**Execution mode: documentation only.**
**The dedicated medical architecture phase will define the detailed safety framework.**

## Purpose

Define a separate protected memory boundary for future medical assistance.

## Restricted memory requirements

| Requirement | Description |
|-------------|-------------|
| Explicit consent | User must explicitly consent to medical memory storage |
| Sensitive-data classification | Medical classified as Restricted |
| Restricted retrieval | Separate retrieval path with audited access |
| Encrypted storage | Encrypted SQLite domain (DPAPI candidate) |
| Access auditing | Every access to restricted memory is logged (redacted) |
| Retention | Until explicit deletion or retention period |
| Export | User-controlled export with protection |
| Deletion | User-requested deletion with audit record |
| Provider eligibility | Medical data never sent to free AI providers |
| Emergency information | Boundaries for emergency information |

## Medical memory prohibitions

- Do not automatically send medical records to free AI providers.
- Do not use stored medical information to autonomously diagnose, prescribe, or change treatment.
- Medical information is information-only; human confirmation required for consequential actions.
- No clinical reliability is assumed for any model.

## Restricted memory isolation

Restricted memory is stored in a separate encrypted storage domain from general memory. General memory queries never return restricted records. Access to restricted memory requires separate authorization and is audited.

## Mermaid restricted memory boundary

```mermaid
flowchart TD
    subgraph General["General memory (SQLite)"]
        GM[General memory records]
    end
    subgraph Restricted["Restricted memory (encrypted domain)"]
        RM[Medical / sensitive records]
    end
    User[User request] --> Gate{Authorization gate}
    Gate -- General --> GM
    Gate -- Restricted --> RM
    Gate -- Denied --> Deny[Access denied]
    RM --> Audit[Access audit redacted]
    Audit --> Log[Redacted audit log]
```

## Related

- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — memory privacy and security controls.
- [MEDICAL_INTELLIGENCE.md](../../intelligence/MEDICAL_INTELLIGENCE.md) — Phase 03 medical intelligence.
- [MEDICAL_SAFETY.md](../../security/MEDICAL_SAFETY.md) — medical safety (if exists).
- [STORAGE_ARCHITECTURE.md](STORAGE_ARCHITECTURE.md) — encryption requirements.
- [ADR-0014](../../../decisions/ADR-0014.md) — medical isolation (Phase 01).
- [ADR-0050](../../../decisions/ADR-0050.md) — sensitive-data isolation decision.