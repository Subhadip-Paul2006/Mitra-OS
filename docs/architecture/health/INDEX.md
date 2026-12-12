# Health Architecture Index — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by these documents. All proposed functionality remains UNIMPLEMENTED.

## Purpose

This directory defines the proposed Mitra Health subsystem: an optional personal health information and self-management assistant for Windows. Mitra Health is explicitly NOT a clinician, diagnostic system, or autonomous medical decision-maker. All components are proposed architecture documentation.

## Documentation inventory (24 files)

| # | Document | Key content |
|---|----------|-------------|
| 1 | INDEX.md | Directory index, boundaries, documentation-only disclaimer |
| 2 | HEALTH_ARCHITECTURE.md | 20 health components, subsystem boundaries, trust-boundary diagram, integration with Phases 02–10 |
| 3 | PRODUCT_SAFETY_BOUNDARIES.md | 20 product safety invariants, each with a future test |
| 4 | HEALTH_REQUEST_CLASSIFICATION.md | Request categories, allowed response class, evidence, permission, confirmation, abstention, escalation, audit |
| 5 | CLINICAL_SAFETY_ENGINE.md | Deterministic safety gateway, high-risk intent recognition, refusal and escalation, incident recording |
| 6 | EMERGENCY_HANDLING.md | Safety-first emergency guidance, life-threatening symptoms, emergency-contact authorization boundary |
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

## Architecture decision records (14)

ADR-0124 through ADR-0137, all PROPOSED:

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

## Visual directory

`docs/architecture/visuals/phase-11/` — 12 proposed Archify specifications (see Phase 11 Visual Index).

## Constraints that apply

- Documentation-only boundary: no Rust source, Cargo changes, crates, or runtime dependencies.
- Zero cost: no paid fallback, no quota evasion, no paid inference.
- Mitra Health is not a medical professional; cannot diagnose, prescribe, or autonomously administer treatment.
- Health data kept local by default; excluded from Graphify indexing per existing ignore policy.
- A non-LLM permission gate must authorize consequential health actions.
- All resource budgets UNBENCHMARKED; all compatibility/regulatory claims UNVERIFIED.
- No commit or push without owner direction.
- Do not start Phase 12.

## Cross-references

- [Phase 11 Roadmap](../../roadmap/PHASE_11.md)
- [Phase 11 Handover](../../handovers/PHASE_11_HANDOVER.md)
- [Phase 10 Handover](../../handovers/PHASE_10_HANDOVER.md) — PARTIAL, inherited blockers
- [Phase 10 Validation Report](../../handovers/PHASE_10_VALIDATION_REPORT.md)
- [Phase 04 Memory Handover](../../handovers/PHASE_04_HANDOVER.md) — restricted medical memory baseline
- [Phase 03 Intelligence Handover](../../handovers/PHASE_03_HANDOVER.md) — model gateway baseline
- [Phase 08 Automation Handover](../../handovers/PHASE_08_HANDOVER.md) — scheduling/approvals/notifications baseline
- [Engineering constitution](../../../AGENTS.md) — invariants and boundaries
