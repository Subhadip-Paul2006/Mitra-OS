# Phase 11 Roadmap — Medical Assistance, Health Data Privacy, Clinical Safety and Restricted Health Workflow Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by these documents. All proposed functionality remains UNIMPLEMENTED.

## Overview

Phase 11 defines the proposed Mitra Health subsystem: an optional personal health information and self-management assistant for Windows. Mitra Health is explicitly NOT a clinician, diagnostic system, or autonomous medical decision-maker. All components, invariants, scenarios, ADRs, and contracts are proposed architecture documentation. Phase 11 inherits Phase 10's PARTIAL acceptance status (documentation complete, mandatory validation BLOCKED). No implementation is authorized without owner direction.

## Scope

The proposed Mitra Health subsystem includes 20 unified health components:

- **Health Request Gateway**, **Clinical Safety Classifier**, **Restricted Action Policy Engine**, **Health Information Retrieval Adapter**, **Medical Source Provenance Manager**, **Health Document Ingestion Gateway**, **Document Extraction and Verification Pipeline**, **Personal Health Vault**, **Consent and Authorization Manager**, **Symptom Journal**, **Medication Reminder Coordinator**, **Appointment Reminder Coordinator**, **Emergency Guidance Policy**, **Caregiver Permission Manager**, **Health Memory Adapter**, **Health Voice Adapter**, **Privacy and Redaction Gateway**, **Health Audit Manager**, **Data Export and Deletion Manager**, **Safety Incident Recorder**

## Key constraints

- Zero cost: no paid fallback or quota evasion
- Documentation-only boundary: no Rust source, Cargo changes, crates, or runtime dependencies
- No commit, push, publish, or start Phase 12 without owner direction
- A non-LLM permission gate must authorize consequential health actions
- Mitra Health is not a medical professional; cannot diagnose, prescribe, or autonomously administer treatment
- Health data kept local by default; excluded from Graphify indexing
- Windows 10/11 x64, 4 GB RAM, no dedicated GPU target; validation required before claiming compatibility
- No mandatory Docker, WSL, Python, or Node.js for end users
- All resource budgets UNBENCHMARKED; all compatibility/regulatory claims UNVERIFIED

## Deliverables

### Health architecture documents (24)

All under `docs/architecture/health/`:

| # | Document | Key content |
|---|----------|-------------|
| 1 | INDEX.md | Directory index, boundaries, documentation-only disclaimer |
| 2 | HEALTH_ARCHITECTURE.md | 20 health components, subsystem boundaries, trust-boundary diagram, integration with Phases 02–10 |
| 3 | PRODUCT_SAFETY_BOUNDARIES.md | 20 product safety invariants, each with a future test |
| 4 | HEALTH_REQUEST_CLASSIFICATION.md | 12 request categories, allowed response class, evidence, permission, confirmation, abstention, escalation, audit |
| 5 | CLINICAL_SAFETY_ENGINE.md | Deterministic safety gateway, high-risk intent recognition, refusal and escalation, incident recording |
| 6 | EMERGENCY_HANDLING.md | Safety-first emergency guidance, 9 life-threatening symptoms, emergency-contact authorization boundary |
| 7 | HEALTH_DATA_VAULT.md | Isolated health data store, encryption, per-user isolation, key management, access control, retention, export, deletion |
| 8 | HEALTH_MEMORY.md | Health memory separated from general memory, provenance and confidence labeling, memory expiration/correction/deletion |
| 9 | MEDICAL_DOCUMENT_PROCESSING.md | Prescription images, lab reports, discharge summaries; 10-stage pipeline with human verification |
| 10 | MEDICATION_REMINDERS.md | User-entered medication schedules, confirmation, offline reminders, user-controlled authority |
| 11 | APPOINTMENT_WORKFLOWS.md | Appointment reminders, follow-up scheduling, clinician questions, preparation checklists |
| 12 | SYMPTOM_JOURNAL.md | Timestamped user-reported entries, severity as user-reported, export, deletion, clinician-ready summaries |
| 13 | HEALTH_INFORMATION_RETRIEVAL.md | Source hierarchy favoring authoritative medical/public-health sources, provenance, citation handling |
| 14 | MULTILINGUAL_HEALTH.md | English, Hindi, Bengali support; medical terminology, code-switching, confirmation prompts |
| 15 | HEALTH_MODEL_ROUTING.md | Reuse of Phase 03 model gateway, model admission criteria, privacy constraints, offline capability |
| 16 | CAREGIVER_ACCESS.md | Explicit user authorization, scoped access, expiration, revocation, access logging, identity verification |
| 17 | PRIVACY_AND_REGULATORY.md | DPDP framework, ABDM, GDPR, HIPAA applicability research; applicability assumptions and uncertainties |
| 18 | HEALTH_SECURITY.md | Health-specific threat model, threats mapped to controls and future tests |
| 19 | OFFLINE_AND_RESOURCE_MANAGEMENT.md | No internet, cloud/local model unavailable, 4 GB RAM pressure, deterministic local functions |
| 20 | OBSERVABILITY_AND_SAFETY_METRICS.md | Audit events, safety-event metrics, resource metrics, user-action metrics, model-output metrics, error telemetry |
| 21 | EXECUTION_SCENARIOS.md | 32 end-to-end health scenarios with Mermaid sequences and acceptance criteria |
| 22 | TECHNOLOGY_FEASIBILITY.md | Health technology candidate evaluations, platform validation; all claims UNVERIFIED |
| 23 | REQUIREMENTS_TRACEABILITY.md | MITRA-HEALTH*, MITRA-CLINSAFE*, MITRA-HEALTHDATA*, MITRA-HEALTHMEM*, MITRA-HEALTHDOC*, MITRA-MEDREM*, MITRA-EMERG*, MITRA-HEALTHVOICE*, MITRA-HEALTHRAG*, MITRA-HEALTHPRIV*, MITRA-HEALTHSEC* |
| 24 | IMPLEMENTATION_CONTRACT.md | Proposed Rust module boundaries, illustrative traits, schemas, future tests |

### Architecture decision records (14)

All under `docs/decisions/`:

- ADR-0124: Mitra Health Subsystem Architecture
- ADR-0125: Health Request Classification and Safety Boundaries
- ADR-0126: Clinical Safety Engine Design
- ADR-0127: Emergency Handling Policy
- ADR-0128: Personal Health Vault and Encryption
- ADR-0129: Health Memory Architecture
- ADR-0130: Medical Document Processing Pipeline
- ADR-0131: Medication Reminders Design
- ADR-0132: Appointment and Follow-up Workflows
- ADR-0133: Symptom Journal Design
- ADR-0134: Health Information Retrieval and Source Provenance
- ADR-0135: Multilingual Health Interaction
- ADR-0136: Health Model Routing
- ADR-0137: Privacy, Regulatory, and Security Framework

### Archify visual artifacts (12)

All under `docs/architecture/visuals/phase-11/`:

1. Health Request Gateway (architecture diagram)
2. Clinical Safety Engine (architecture diagram)
3. Emergency Handling (architecture diagram)
4. Personal Health Vault (architecture diagram)
5. Health Memory (architecture diagram)
6. Medical Document Processing (architecture diagram)
7. Medication Reminders (architecture diagram)
8. Appointment Workflows (architecture diagram)
9. Symptom Journal (architecture diagram)
10. Health Information Retrieval (architecture diagram)
11. Multilingual Health (architecture diagram)
12. Health Model Routing (architecture diagram)

**HTML generation BLOCKED**: all `node` commands beyond `node --version` are denied by the bash safety classifier; Archify `.html` artifacts cannot be generated in this phase.

### Index and roadmap updates

- `docs/INDEX.md` — Phase 11 paragraph added
- `docs/decisions/INDEX.md` — ADR-0124 through ADR-0137 rows added
- `docs/roadmap/CURRENT_PHASE.md` — Phase 11 completion paragraph added
- `docs/roadmap/PHASE_11.md` — this file
- `docs/handovers/PHASE_11_HANDOVER.md` — Phase 11 handover
- `docs/architecture/health/INDEX.md` — Health docs directory index
- `docs/architecture/visuals/phase-11/INDEX.md` — Phase 11 visual index

## Acceptance criteria

| # | Criterion | Expected result | Status |
|---|-----------|-----------------|--------|
| 1 | All 24 health architecture documents exist | 24 docs under `docs/architecture/health/` with documentation-only disclaimers | PASS |
| 2 | ADR-0124 through ADR-0137 created | 14 ADRs under `docs/decisions/` with PROPOSED status | PASS |
| 3 | All 12 Archify JSON specs exist | 12 JSON specs under `docs/architecture/visuals/phase-11/` | PASS |
| 4 | Archify HTML generation | `.html` artifacts + receipts generated | BLOCKED (node command denial) |
| 5 | Mermaid CLI validation | All Phase 11 Mermaid diagrams valid via mermaid-cli | BLOCKED (node command denial; manually reviewed only) |
| 6 | Indexes updated for Phase 11 | `docs/INDEX.md`, `docs/decisions/INDEX.md`, `docs/roadmap/CURRENT_PHASE.md`, `docs/architecture/health/INDEX.md`, `docs/architecture/visuals/phase-11/INDEX.md` | PASS |
| 7 | Graphify refresh | Graphify graph updated for Phase 11 | BLOCKED (graphify CLI not invocable) |
| 8 | PHASE_11_HANDOVER.md created | Phase 11 handover document | PASS |
| 9 | Final validation report with GO/NO-GO | Phase 11 acceptance determination | PASS |
| 10 | Documentation-only boundary — no Rust/Cargo changes | No Rust source, Cargo changes, crates, or runtime dependencies added | PASS |
| 11 | Resource budgets UNBENCHMARKED; compatibility claims UNVERIFIED | All budgets marked UNBENCHMARKED, all compatibility UNVERIFIED | PASS |

**FINAL ACCEPTANCE GATE: PARTIAL** — documentation deliverables substantially complete; mandatory validation blocked (Archify HTML, Mermaid CLI, Graphify). No commit or push made. Phase 11 remains documentation-only pending owner authorization for implementation.

## Dependencies

- Phase 02: core runtime architecture (task lifecycle, cancellation, event model, permission gate, audit)
- Phase 03: AI intelligence architecture (model gateway, structured outputs, provider resilience, quota management)
- Phase 04: memory architecture (restricted medical memory domain, memory admission pipeline)
- Phase 05: voice architecture (multilingual EN/HI/BN, speech recognition, TTS, voice security)
- Phase 06: connectors architecture (calendar, OAuth, MCP trust boundaries)
- Phase 07: research architecture (source provenance, citation verification, browser security)
- Phase 08: automation architecture (scheduling, human approvals, notification delivery)
- Phase 10: Windows security model (UAC, ACL, integrity levels, permission boundaries)

## Open decisions

- Exact encryption approach for health vault (DPAPI candidate, UNVERIFIED; requires Windows security testing)
- Identity verification method for caregiver access (UNVERIFIED)
- Regulatory applicability (DPDP, ABDM, GDPR, HIPAA) — all UNVERIFIED; requires qualified legal review
- Medical device software classification — UNVERIFIED; requires legal review
- Model selection for health routing — none committed; all UNVERIFIED
- Clinical safety evaluation — independent evaluator to be defined; not performed in this phase
- All resource budgets — UNBENCHMARKED pending target-device validation

## Next phase

No next phase defined. Phase 11 remains documentation-only pending owner authorization for implementation. Do not start Phase 12.

## Cross-references

- [Phase 11 Health Architecture Index](../architecture/health/INDEX.md)
- [Phase 11 ADRs](../decisions/INDEX.md) — ADR-0124 through ADR-0137
- [Phase 11 Visual Index](../architecture/visuals/phase-11/INDEX.md)
- [Phase 11 Handover](../handovers/PHASE_11_HANDOVER.md)
- [Phase 10 Handover](../handovers/PHASE_10_HANDOVER.md) — PARTIAL, inherited blockers
- [Phase 10 Validation Report](../handovers/PHASE_10_VALIDATION_REPORT.md)
- [Engineering constitution](../../AGENTS.md) — invariants and boundaries
