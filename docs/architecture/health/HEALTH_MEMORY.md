# Health Memory Architecture — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the health memory architecture, integrating with Phase 04 Memory. Health memory is separated from general memory. Every stored item carries provenance and confidence labeling. AI-generated guesses are never authoritative medical facts.

## Integration with Phase 04

Health memory builds on Phase 04 Memory Architecture:
- SQLite storage (ADR-0043 candidate) as persistence engine.
- Restricted medical memory domain (RESTRICTED_MEMORY.md) for medical/credential data.
- Memory admission pipeline (8 stages: extraction → classification → privacy check → evidence validation → duplicate detection → conflict detection → authorization → persistence).
- Memory taxonomy (13 categories) extended with health categories.
- Resource management (3 profiles: Ultra Lite 4 GB / Balanced 8 GB / Performance 16 GB+).
- Memory consolidation, temporal memory, backup/portability.

## Health memory categories (separated from general memory)

| # | Category | Description | Provenance | Confidence |
|---|----------|-------------|------------|------------|
| 1 | User-reported observations | Timestamped symptom journal entries, user-reported symptoms | user-reported | user-reported (not clinically assessed) |
| 2 | Imported medical records | Prescription images, lab reports, discharge summaries | imported-record | extraction-confidence (OCR/text) |
| 3 | Verified metadata | User-confirmed record metadata (e.g., confirmed medication name) | user-confirmed | high |
| 4 | Medication schedules | User-entered medication schedules and reminders | user-entered | high (schedule only, not medical appropriateness) |
| 5 | Historical journal entries | Past symptom journal entries | user-reported | user-reported |
| 6 | AI-generated summaries | Summaries of health documents or journal entries | AI-generated | unverified-inference |
| 7 | Unverified model inferences | Model-generated health suggestions not verified by human | AI-generated | unverified-inference (not authoritative) |

## Provenance and confidence labeling

Every stored health memory item includes:
- **provenance**: user-reported | imported-record | user-confirmed | user-entered | AI-generated
- **confidence**: high | unverified-inference | user-reported | extraction-confidence
- **verification_status**: unverified | user-confirmed | clinician-verified (future)
- **source**: the originating document, user entry, or model
- **timestamp**: creation time and last verification time
- **expiration_time**: optional memory expiration
- **supersedes**: reference to superseded item (temporal memory)

Rules:
- AI-generated guesses are never authoritative medical facts.
- User-reported observations are clearly distinguished from medical conclusions.
- Medication schedules confirm only the configured schedule, not that a dose is medically appropriate or was taken.
- Unverified model inferences are labeled and never presented as clinical decisions.

## Memory operations

| Operation | Behavior |
|-----------|----------|
| Write | Through memory admission pipeline; user cannot self-authorize writes; model cannot self-authorize writes |
| Read | Hard privacy and authorization filters before relevance ranking; provenance returned with each item |
| Correction | User-initiated correction; supersession relationship recorded; audit logged |
| Deletion | User-initiated deletion; deletion completeness verified; revoked access terminated |
| Expiration | Temporal memory expiration_time; expired items flagged for review or removal |
| Consolidation | Phase 04 consolidation operations applied to health memory with privacy filters |

## Memory expiration, correction, and deletion

- **Expiration**: items carry an optional expiration_time; expired items are flagged for user review.
- **Correction**: users may correct their own entries; corrections create supersession records; original retained for audit.
- **Deletion**: users may delete health data; deletion is verified for completeness; consent revocation terminates associated access.

## Integration with other phases

- **Phase 02 Core**: task lifecycle, cancellation, permission gate, audit.
- **Phase 03 AI Intelligence**: model gateway, structured output validation, sensitive-data routing (medical data never transmitted to free AI providers).
- **Phase 04 Memory**: SQLite storage, restricted medical memory domain, admission pipeline, backup/portability.
- **Phase 05 Voice**: health voice input stored as user-reported observations with transcription confidence.
- **Phase 08 Automation**: durable scheduler for medication/appointment reminders; human approvals for consequential actions.
- **Phase 10 Windows**: file system integration for document import; Windows permissions for vault access.

## Documentation-only boundary

Health memory is proposed architecture documentation. No health memory is implemented. No real health data is stored. No AI inference is performed. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Health memory schema fields and confidence label taxonomy — UNVERIFIED; requires clinical safety review.
- Memory expiration defaults for health data — UNVERIFIED.
- Clinician-verified status workflow — requires external clinical integration; UNVERIFIED.
