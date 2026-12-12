# Symptom Journal — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design a symptom journal for user-reported symptom tracking. Entries are clearly distinguished from medical conclusions. Mitra Health does not automatically infer diagnoses.

## Symptom journal features

| # | Feature | Description |
|---|---------|-------------|
| 1 | Timestamped entries | Each entry has a creation timestamp and observation time |
| 2 | User-reported symptoms | Symptoms are reported by the user, not clinically assessed |
| 3 | Severity as user-reported | Severity is user-reported information, not a clinical assessment |
| 4 | Optional contextual notes | User may add context (triggers, duration, related factors) |
| 5 | Corrections | Users may correct their own entries; supersession recorded |
| 6 | Export | User-initiated export of journal entries |
| 7 | Deletion | User-initiated deletion of journal entries |
| 8 | Clinician-ready summaries | Summaries formatted for sharing with clinicians (user-controlled) |

## Symptom journal entry schema (illustrative)

| Field | Description | Provenance |
|-------|-------------|------------|
| entry_id | Unique identifier | system |
| timestamp | Entry creation time | system |
| observation_time | When symptoms were observed | user-reported |
| symptoms | User-reported symptoms | user-reported |
| severity | User-reported severity | user-reported (not clinical) |
| notes | Optional contextual notes | user-reported |
| provenance | user-reported | user-reported |
| confidence | user-reported | user-reported |
| supersedes | Reference to superseded entry (corrections) | system |
| expiration_time | Optional expiration | system |

## Key rules

1. **Observations, not conclusions.** Symptom journal entries are user-reported observations. They are clearly distinguished from medical conclusions.
2. **No automatic diagnosis.** Mitra Health does not automatically infer diagnoses from journal entries.
3. **Severity is user-reported.** Severity labels are user-reported information, not a clinical assessment.
4. **User ownership.** Users create, correct, export, and delete their own journal entries.
5. **Provenance labeling.** Every entry carries provenance = user-reported and confidence = user-reported.
6. **Audit logging.** All journal operations (create, correct, export, delete) are audited with actor and timestamp.

## Symptom journal workflow (Mermaid)

```mermaid
flowchart TD
    U[User creates symptom entry] --> Store[Store entry in health vault]
    Store --> Provenance[Provenance = user-reported; confidence = user-reported]
    Provenance --> Audit[Log entry creation in audit]
    Correct[User corrects entry] --> Supersede[Create supersession record]
    Supersede --> Audit2[Log correction in audit]
    Export[User requests export] --> ExportData[Export journal entries]
    ExportData --> Audit3[Log export in audit]
    Delete[User deletes entry] --> Remove[Remove entry]
    Remove --> Audit4[Log deletion in audit]
    Summary[User requests clinician-ready summary] --> Format[Format summary for clinician sharing]
    Format --> UserControl[User controls sharing; no silent transmission]
```

## Clinician-ready summaries

- Summaries are formatted for the user to share with clinicians.
- Sharing is user-controlled; no silent transmission to clinicians.
- Summaries include provenance labels (user-reported observations, not clinical conclusions).
- Summaries carry a disclaimer that entries are user-reported, not clinically assessed.

## Integration with other phases

- **Phase 04 Memory**: journal entries stored as health memory (user-reported observations category); memory admission pipeline; backup/portability.
- **Phase 08 Automation**: durable scheduler for journal reminders (optional); human approvals not required for journaling (user-owned).
- **Phase 10 Windows**: file system integration for journal export.
- **Phase 11 Health Data Vault**: encrypted storage; access control; audit logging.
- **Phase 11 Health Memory**: provenance and confidence labeling; temporal memory (supersession, expiration).

## Documentation-only boundary

Symptom journaling is proposed architecture documentation. No journal is implemented. No real symptom data is stored. No summaries are generated. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Journal entry schema fields — UNVERIFIED; requires clinical safety review.
- Export format and content — UNVERIFIED.
- Clinician-ready summary template — UNVERIFIED.
- Journal retention defaults — UNVERIFIED.
