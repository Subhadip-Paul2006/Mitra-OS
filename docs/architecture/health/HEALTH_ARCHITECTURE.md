# Health Architecture — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All components are UNIMPLEMENTED.

## Purpose

Define the proposed unified Mitra Health architecture: an optional personal health information and self-management assistant for Windows. Mitra Health is explicitly NOT a clinician, diagnostic system, or autonomous medical decision-maker. All components, data flows, and trust boundaries below are proposed contracts inside Markdown only.

## Product safety position

Mitra Health must explicitly separate:

1. **General health information** — educational medical information from authoritative sources; no diagnosis, no treatment advice.
2. **Personal health record organization** — user-entered and imported records; user remains the authority.
3. **User-confirmed self-management** — medication schedules, symptom journal, appointments created and confirmed by the user.
4. **High-risk clinical requests requiring abstention or professional escalation** — diagnosis requests, dose-change requests, emergency symptoms; abstain or escalate to qualified professionals.
5. **Prohibited autonomous clinical actions** — autonomous diagnosis, prescribing, dose changes, treatment cessation, emergency-service contact, silent record modification.

## Unified health components (20)

| # | Component | Responsibility | Integration point |
|---|-----------|----------------|-------------------|
| 1 | Health Request Gateway | Entry point for health requests; classifies and routes | Phase 02 Core task admission; Phase 03 gateway |
| 2 | Clinical Safety Classifier | Deterministic high-risk intent recognition; refusal/escalation | Phase 03 structured validation |
| 3 | Restricted Action Policy Engine | Enforces prohibited autonomous clinical actions | Phase 02 permission gate; Phase 08 human approvals |
| 4 | Health Information Retrieval Adapter | Authoritative medical/public-health source retrieval | Phase 07 research; Phase 03 gateway |
| 5 | Medical Source Provenance Manager | Source provenance, citation handling, contradictory sources | Phase 07 source provenance / evidence model |
| 6 | Health Document Ingestion Gateway | Authorized ingestion of health documents | Phase 04 memory admission pipeline |
| 7 | Document Extraction and Verification Pipeline | OCR/text extraction, confidence assessment, human verification | Phase 04 ingestion; user verification |
| 8 | Personal Health Vault | Isolated health data store; encryption, access control | Phase 04 restricted memory domain |
| 9 | Consent and Authorization Manager | User consent, caregiver authorization, revocation | Phase 02 permission gate; Phase 08 human approvals |
| 10 | Symptom Journal | Timestamped user-reported symptom entries | Phase 04 memory |
| 11 | Medication Reminder Coordinator | User-entered medication schedules; reminders | Phase 08 durable scheduler |
| 12 | Appointment Reminder Coordinator | Appointment reminders; follow-up scheduling | Phase 08 durable scheduler; Phase 06 calendar |
| 13 | Emergency Guidance Policy | Safety-first emergency guidance; escalation boundary | Phase 02 emergency stop |
| 14 | Caregiver Permission Manager | Scoped caregiver access; expiration; revocation; logging | Phase 08 approvals; Phase 06 OAuth concepts |
| 15 | Health Memory Adapter | Health memory separated from general memory; provenance labeling | Phase 04 memory |
| 16 | Health Voice Adapter | Multilingual health voice interaction | Phase 05 voice |
| 17 | Privacy and Redaction Gateway | Data minimization, redaction, consent-based transmission | Phase 03 sensitive-data routing |
| 18 | Health Audit Manager | Audit logging of health actions; consent revocation latency | Phase 02 observability |
| 19 | Data Export and Deletion Manager | Health data export; deletion; recovery | Phase 04 backup/portability |
| 20 | Safety Incident Recorder | Records safety incidents; clinical safety false negatives | Phase 02 audit; Phase 03 observability |

## Health request flow (Mermaid)

```mermaid
flowchart TD
    U[User] -->|health request| G[Health Request Gateway]
    G -->|classify| C[Clinical Safety Classifier]
    C -->|high risk| R[Restricted Action Policy Engine]
    C -->|general/info| I[Health Information Retrieval Adapter]
    C -->|self-management| S[Symptom Journal / Medication Reminder / Appointment Reminder]
    R -->|abstain/escalate| E[Emergency Guidance Policy / professional escalation]
    R -->|permitted-with-confirmation| P[User confirmation required]
    P -->|confirmed| A[Action within bounds]
    P -->|declined| D[Declined; audit recorded]
    I -->|source provenance| M[Medical Source Provenance Manager]
    M -->|cite| U
    A -->|audit| H[Health Audit Manager]
    E -->|audit| H
    D -->|audit| H
    S -->|store| V[Personal Health Vault]
    V -->|audit| H
```

## Trust boundaries

- **User ↔ Health Request Gateway**: user initiates; gateway classifies.
- **Health Request Gateway ↔ Clinical Safety Classifier**: all health requests pass through safety classification before any action.
- **Clinical Safety Classifier ↔ Restricted Action Policy Engine**: high-risk requests are refused or escalated; no autonomous clinical action.
- **Personal Health Vault ↔ Consent and Authorization Manager**: vault access requires explicit consent; caregiver access requires separate authorization.
- **Mitra Health ↔ External medical sources**: information retrieval only; no diagnosis; source provenance preserved; no fabricated citations.
- **Mitra Health ↔ Emergency services**: emergency guidance presented only; no autonomous emergency contact; any notification requires explicit user authorization and verified delivery.

## Integration with existing subsystems

- **Phase 02 Core**: task lifecycle, cancellation, emergency stop, resource admission, permission gate, audit.
- **Phase 03 AI Intelligence**: model gateway, quota management, deterministic-first execution, medical intelligence isolation, structured output validation.
- **Phase 04 Memory**: SQLite storage, restricted medical memory domain, memory admission pipeline, backup/portability, resource profiles.
- **Phase 05 Voice**: multilingual voice (EN/HI/BN), speech recognition/generation, offline voice, voice security.
- **Phase 06 Connectors**: calendar integration for appointment reminders; no silent booking or transmission.
- **Phase 07 Research**: source provenance, evidence model, citation verification, contradiction analysis.
- **Phase 08 Automation**: durable scheduler, human approvals, notification system, offline automation, Windows background execution.
- **Phase 09 Coding**: module boundaries, coding sessions (not part of health runtime).
- **Phase 10 Windows**: Windows permissions, security, hardware access, file system integration.

Duplication policy: do not duplicate existing schedulers, model gateways, or permission infrastructure. Reuse Phase 03 gateway, Phase 04 storage, Phase 08 scheduler/approvals/notifications, Phase 10 Windows integration.

## Health data categories and classifications

| Category | Classification | Storage domain | Consent required |
|----------|---------------|----------------|------------------|
| General health information | Internal | General memory | No |
| User-reported symptom observations | Personal | Health vault | Yes |
| Imported medical records | Medical | Restricted health vault (encrypted) | Yes |
| Medication schedules | Personal | Health vault | Yes |
| Appointment reminders | Personal | Health vault | Yes |
| AI-generated health summaries | Unverified inference | Health vault, labeled unverified | Yes |
| Caregiver authorization records | Sensitive | Health vault | Yes |
| Health audit records | Sensitive | Audit store | No (audit) |

Health data is kept local by default and excluded from Graphify indexing per the existing ignore policy. Health data is never transmitted to free AI providers without explicit consent.

## Resource profiles

| Profile | Target RAM | Behavior |
|---------|-----------|----------|
| Ultra Lite | 4 GB | Lazy initialization, disk-based retrieval, on-demand model loading, bounded queues |
| Balanced | 8 GB | Moderate caching, selective local model loading |
| Performance | 16 GB+ | Full feature set within bounds |

All resource budgets are UNBENCHMARKED. Health vault and reminder functions prefer deterministic local operation where feasible.

## Documentation-only boundary

All components, diagrams, and schemas in this document are proposed architecture documentation. No executable health subsystem exists. No real patient records are processed. No live AI inference is performed. No medical actions are executed. Implementation requires explicit owner authorization.

## Open decisions

- Exact health vault encryption approach (Windows DPAPI candidate) — UNVERIFIED.
- Authoritative medical source list and jurisdiction — UNVERIFIED.
- Health model selection and local inference hardware fit — UNVERIFIED.
- Emergency-contact delivery mechanism and verification — requires separate explicit user authorization.
- Caregiver identity verification approach — UNVERIFIED.
