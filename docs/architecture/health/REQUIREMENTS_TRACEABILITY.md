# Requirements Traceability — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED. All requirement IDs are proposed future identifiers; no requirement has been implemented, tested, or verified.

## Purpose

Map all Phase 11 requirements to architecture documents, ADRs, diagrams, future implementation contracts, and acceptance tests. This traceability matrix is proposed documentation only; no requirement has been validated against implemented behavior.

## Requirement ID families

| Family | Scope | Example IDs |
|--------|-------|-------------|
| MITRA-HEALTH | General health subsystem requirements | MITRA-HEALTH-001 |
| MITRA-CLINSAFE | Clinical safety requirements | MITRA-CLINSAFE-001 |
| MITRA-HEALTHDATA | Health data vault and storage requirements | MITRA-HEALTHDATA-001 |
| MITRA-HEALTHMEM | Health memory requirements | MITRA-HEALTHMEM-001 |
| MITRA-HEALTHDOC | Medical document processing requirements | MITRA-HEALTHDOC-001 |
| MITRA-MEDREM | Medication reminder requirements | MITRA-MEDREM-001 |
| MITRA-EMERG | Emergency handling requirements | MITRA-EMERG-001 |
| MITRA-HEALTHVOICE | Health voice interaction requirements | MITRA-HEALTHVOICE-001 |
| MITRA-HEALTHRAG | Health information retrieval requirements | MITRA-HEALTHRAG-001 |
| MITRA-HEALTHPRIV | Health privacy and regulatory requirements | MITRA-HEALTHPRIV-001 |
| MITRA-HEALTHSEC | Health security requirements | MITRA-HEALTHSEC-001 |

## Requirements traceability matrix

| Req ID | Requirement (proposed) | Architecture doc | ADR | Diagram | Implementation contract | Acceptance test (future) |
|--------|------------------------|------------------|-----|---------|------------------------|--------------------------|
| MITRA-HEALTH-001 | Optional Mitra Health subsystem | HEALTH_ARCHITECTURE.md | ADR-0124 | Health Request Gateway | IMPLEMENTATION_CONTRACT.md | Subsystem initialization test |
| MITRA-HEALTH-002 | Not a clinician or diagnostic system | HEALTH_ARCHITECTURE.md | ADR-0124 | — | — | Disclaimer presence test |
| MITRA-HEALTH-003 | Five data separation levels | HEALTH_ARCHITECTURE.md | ADR-0124 | — | — | Data separation boundary test |
| MITRA-HEALTH-004 | 20 unified health components | HEALTH_ARCHITECTURE.md | ADR-0124 | All 12 Archify specs | IMPLEMENTATION_CONTRACT.md | Component inventory test |
| MITRA-CLINSAFE-001 | Deterministic rule-based clinical safety engine | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | IMPLEMENTATION_CONTRACT.md | Safety engine fail-closed test |
| MITRA-CLINSAFE-002 | High-risk intent recognition | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | High-risk intent recognition test |
| MITRA-CLINSAFE-003 | Prohibited autonomous clinical actions | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | Prohibited action denial test |
| MITRA-CLINSAFE-004 | Fail-closed when classifier unavailable | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | Classifier unavailable test |
| MITRA-CLINSAFE-005 | Model output inspection | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | Unsupported claim flag test |
| MITRA-CLINSAFE-006 | Refusal and escalation | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | Refusal issuance test |
| MITRA-CLINSAFE-007 | Safety incident recording | CLINICAL_SAFETY_ENGINE.md | ADR-0126 | Clinical Safety Engine | — | Incident recording test |
| MITRA-EMERG-001 | 9 emergency symptom types | EMERGENCY_HANDLING.md | ADR-0127 | Emergency Handling | — | Emergency symptom recognition test |
| MITRA-EMERG-002 | Guidance only, no autonomous emergency contact | EMERGENCY_HANDLING.md | ADR-0127 | Emergency Handling | — | No autonomous contact test |
| MITRA-EMERG-003 | Explicit user authorization for future notification | EMERGENCY_HANDLING.md | ADR-0127 | — | — | Authorization gate test |
| MITRA-EMERG-004 | No unverified location-specific emergency claims | EMERGENCY_HANDLING.md | ADR-0127 | — | — | Location claim audit test |
| MITRA-EMERG-005 | Suicidal crisis handling | EMERGENCY_HANDLING.md | ADR-0127 | — | — | Crisis helpline info test |
| MITRA-HEALTHDATA-001 | Encryption at rest (DPAPI candidate) | HEALTH_DATA_VAULT.md | ADR-0128 | Personal Health Vault | IMPLEMENTATION_CONTRACT.md | Encryption at rest test |
| MITRA-HEALTHDATA-002 | Per-user isolation | HEALTH_DATA_VAULT.md | ADR-0128 | Personal Health Vault | — | Cross-user access denial test |
| MITRA-HEALTHDATA-003 | Consent-gated access | HEALTH_DATA_VAULT.md | ADR-0128 | Personal Health Vault | — | Consent-gated access test |
| MITRA-HEALTHDATA-004 | Excluded from Graphify indexing | HEALTH_DATA_VAULT.md | ADR-0128 | — | — | Graphify exclusion test |
| MITRA-HEALTHDATA-005 | Data lifecycle: retention, deletion, export | HEALTH_DATA_VAULT.md | ADR-0128 | — | — | Deletion completeness test |
| MITRA-HEALTHMEM-001 | Separated from general memory | HEALTH_MEMORY.md | ADR-0129 | Health Memory | — | Memory separation test |
| MITRA-HEALTHMEM-002 | 7 health memory categories | HEALTH_MEMORY.md | ADR-0129 | Health Memory | — | Memory category test |
| MITRA-HEALTHMEM-003 | Provenance and confidence labeling | HEALTH_MEMORY.md | ADR-0129 | Health Memory | — | Provenance labeling test |
| MITRA-HEALTHMEM-004 | AI-generated inferences marked unverified | HEALTH_MEMORY.md | ADR-0129 | Health Memory | — | Unverified inference label test |
| MITRA-HEALTHMEM-005 | Expiration, correction, deletion | HEALTH_MEMORY.md | ADR-0129 | Health Memory | — | Memory expiration test |
| MITRA-HEALTHDOC-001 | 6 document types | MEDICAL_DOCUMENT_PROCESSING.md | ADR-0130 | Medical Document Processing | — | Document type handling test |
| MITRA-HEALTHDOC-002 | 10-stage pipeline with human verification | MEDICAL_DOCUMENT_PROCESSING.md | ADR-0130 | Medical Document Processing | — | Pipeline stage test |
| MITRA-HEALTHDOC-003 | Low-confidence OCR never auto-converted | MEDICAL_DOCUMENT_PROCESSING.md | ADR-0130 | Medical Document Processing | — | OCR confidence threshold test |
| MITRA-HEALTHDOC-004 | Document safety screening rejects malicious files | MEDICAL_DOCUMENT_PROCESSING.md | ADR-0130 | Medical Document Processing | — | Malicious file rejection test |
| MITRA-HEALTHDOC-005 | Provenance recording for stored documents | MEDICAL_DOCUMENT_PROCESSING.md | ADR-0130 | — | — | Provenance record test |
| MITRA-MEDREM-001 | User-entered medication reminders only | MEDICATION_REMINDERS.md | ADR-0131 | Medication Reminders | — | User-entered only test |
| MITRA-MEDREM-002 | Schedule confirmation only, not medical appropriateness | MEDICATION_REMINDERS.md | ADR-0131 | Medication Reminders | — | Schedule-only confirmation test |
| MITRA-MEDREM-003 | Explicit user confirmation for creation/modification | MEDICATION_REMINDERS.md | ADR-0131 | Medication Reminders | — | Confirmation requirement test |
| MITRA-MEDREM-004 | Phase 08 durable scheduler integration | MEDICATION_REMINDERS.md | ADR-0131 | Medication Reminders | — | Scheduler integration test |
| MITRA-MEDREM-005 | Lifecycle states and transition rules | MEDICATION_REMINDERS.md | ADR-0131 | — | — | Lifecycle state test |
| MITRA-MEDREM-006 | Missed reminder logged, no automatic escalation | MEDICATION_REMINDERS.md | ADR-0131 | — | — | Missed reminder handling test |
| MITRA-MEDREM-007 | Offline/sleep behavior with checkpoint | MEDICATION_REMINDERS.md | ADR-0131 | — | — | Offline reminder test |
| MITRA-MEDREM-008 | Notification privacy | MEDICATION_REMINDERS.md | ADR-0131 | — | — | Notification privacy test |
| MITRA-EMERG-006 | Emergency guidance content per symptom | EMERGENCY_HANDLING.md | ADR-0127 | Emergency Handling | — | Guidance content test |
| MITRA-EMERG-007 | Fail-safe: uncertain symptom treated as serious | EMERGENCY_HANDLING.md | ADR-0127 | Emergency Handling | — | Fail-safe behavior test |
| MITRA-HEALTHVOICE-001 | English, Hindi, Bengali support | MULTILINGUAL_HEALTH.md | ADR-0135 | Multilingual Health | — | Language support test |
| MITRA-HEALTHVOICE-002 | Code-switching support | MULTILINGUAL_HEALTH.md | ADR-0135 | Multilingual Health | — | Code-switching test |
| MITRA-HEALTHVOICE-003 | Human confirmation before medication changes | MULTILINGUAL_HEALTH.md | ADR-0135 | — | — | Medication confirmation test |
| MITRA-HEALTHVOICE-004 | Low-confidence transcription flagged | MULTILINGUAL_HEALTH.md | ADR-0135 | — | — | Transcription confidence test |
| MITRA-HEALTHRAG-001 | Source hierarchy: 5 tiers | HEALTH_INFORMATION_RETRIEVAL.md | ADR-0134 | Health Information Retrieval | — | Source hierarchy test |
| MITRA-HEALTHRAG-002 | Citations never fabricated | HEALTH_INFORMATION_RETRIEVAL.md | ADR-0134 | — | — | Citation fabrication test |
| MITRA-HEALTHRAG-003 | Source provenance record schema | HEALTH_INFORMATION_RETRIEVAL.md | ADR-0134 | — | — | Provenance schema test |
| MITRA-HEALTHRAG-004 | Uncertainty communication | HEALTH_INFORMATION_RETRIEVAL.md | ADR-0134 | — | — | Uncertainty label test |
| MITRA-HEALTHRAG-005 | Disclaimer: not medical advice | HEALTH_INFORMATION_RETRIEVAL.md | ADR-0134 | — | — | Disclaimer presence test |
| MITRA-HEALTHPRIV-001 | DPDP applicability research | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Regulatory review test |
| MITRA-HEALTHPRIV-002 | ABDM applicability research | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Regulatory review test |
| MITRA-HEALTHPRIV-003 | GDPR applicability research | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Regulatory review test |
| MITRA-HEALTHPRIV-004 | HIPAA applicability research | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Regulatory review test |
| MITRA-HEALTHPRIV-005 | Explicit, recorded, revocable consent | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Consent management test |
| MITRA-HEALTHPRIV-006 | Data subject rights (access, correction, deletion) | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Data subject rights test |
| MITRA-HEALTHPRIV-007 | Medical device classification research | PRIVACY_AND_REGULATORY.md | ADR-0137 | — | — | Legal review test |
| MITRA-HEALTHSEC-001 | 16 health-specific threats mapped to controls | HEALTH_SECURITY.md | ADR-0137 | — | — | Threat control test |
| MITRA-HEALTHSEC-002 | Defense in depth | HEALTH_SECURITY.md | ADR-0137 | — | — | Defense in depth test |
| MITRA-HEALTHSEC-003 | Fail-closed security behavior | HEALTH_SECURITY.md | ADR-0137 | — | — | Fail-closed test |
| MITRA-HEALTHSEC-004 | User authority over health data | HEALTH_SECURITY.md | ADR-0137 | — | — | User authority test |
| MITRA-HEALTHSEC-005 | Audit everything | HEALTH_SECURITY.md | ADR-0137 | — | — | Audit completeness test |
| MITRA-HEALTHSEC-006 | No silent actions | HEALTH_SECURITY.md | ADR-0137 | — | — | No silent action test |

## ADR traceability

| ADR | Decision | Related requirement families |
|-----|----------|------------------------------|
| ADR-0124 | Mitra Health Subsystem Architecture | MITRA-HEALTH* |
| ADR-0125 | Health Request Classification and Safety Boundaries | MITRA-HEALTH*, MITRA-CLINSAFE* |
| ADR-0126 | Clinical Safety Engine Design | MITRA-CLINSAFE* |
| ADR-0127 | Emergency Handling Policy | MITRA-EMERG* |
| ADR-0128 | Personal Health Vault and Encryption | MITRA-HEALTHDATA* |
| ADR-0129 | Health Memory Architecture | MITRA-HEALTHMEM* |
| ADR-0130 | Medical Document Processing Pipeline | MITRA-HEALTHDOC* |
| ADR-0131 | Medication Reminders Design | MITRA-MEDREM* |
| ADR-0132 | Appointment and Follow-up Workflows | MITRA-HEALTH*, MITRA-MEDREM* |
| ADR-0133 | Symptom Journal Design | MITRA-HEALTHMEM* |
| ADR-0134 | Health Information Retrieval and Source Provenance | MITRA-HEALTHRAG* |
| ADR-0135 | Multilingual Health Interaction | MITRA-HEALTHVOICE* |
| ADR-0136 | Health Model Routing | MITRA-HEALTH*, MITRA-CLINSAFE* |
| ADR-0137 | Privacy, Regulatory, and Security Framework | MITRA-HEALTHPRIV*, MITRA-HEALTHSEC* |

## Archify diagram traceability

| Archify spec | Architecture doc | Related requirement families |
|--------------|------------------|------------------------------|
| Health Request Gateway | HEALTH_REQUEST_CLASSIFICATION.md | MITRA-HEALTH* |
| Clinical Safety Engine | CLINICAL_SAFETY_ENGINE.md | MITRA-CLINSAFE* |
| Emergency Handling | EMERGENCY_HANDLING.md | MITRA-EMERG* |
| Personal Health Vault | HEALTH_DATA_VAULT.md | MITRA-HEALTHDATA* |
| Health Memory | HEALTH_MEMORY.md | MITRA-HEALTHMEM* |
| Medical Document Processing | MEDICAL_DOCUMENT_PROCESSING.md | MITRA-HEALTHDOC* |
| Medication Reminders | MEDICATION_REMINDERS.md | MITRA-MEDREM* |
| Appointment Workflows | APPOINTMENT_WORKFLOWS.md | MITRA-MEDREM* |
| Symptom Journal | SYMPTOM_JOURNAL.md | MITRA-HEALTHMEM* |
| Health Information Retrieval | HEALTH_INFORMATION_RETRIEVAL.md | MITRA-HEALTHRAG* |
| Multilingual Health | MULTILINGUAL_HEALTH.md | MITRA-HEALTHVOICE* |
| Health Model Routing | HEALTH_MODEL_ROUTING.md | MITRA-HEALTH*, MITRA-CLINSAFE* |

## Future implementation contract traceability

| Contract element | Source doc | Related requirement families |
|------------------|------------|------------------------------|
| Proposed Rust module boundaries | IMPLEMENTATION_CONTRACT.md | MITRA-HEALTH* |
| Illustrative traits | IMPLEMENTATION_CONTRACT.md | MITRA-CLINSAFE*, MITRA-HEALTHDATA* |
| Schemas | IMPLEMENTATION_CONTRACT.md | MITRA-HEALTHMEM*, MITRA-HEALTHDOC* |
| Future tests | IMPLEMENTATION_CONTRACT.md | All families |

## Acceptance test mapping (future — not executed in Phase 11)

| Test area | Related requirement families | Test status |
|-----------|------------------------------|-------------|
| 20 product safety invariants | MITRA-CLINSAFE*, MITRA-HEALTHSEC* | Future test defined in PRODUCT_SAFETY_BOUNDARIES.md; not executed |
| 32 execution scenarios | All families | EXECUTION_SCENARIOS.md; not validated |
| 16 health-specific threats | MITRA-HEALTHSEC* | HEALTH_SECURITY.md; controls not tested |
| Resource budgets | MITRA-HEALTH*, MITRA-HEALTHDATA* | UNBENCHMARKED; target-device validation required |
| Regulatory applicability | MITRA-HEALTHPRIV* | UNVERIFIED; qualified legal review required |
| Clinical safety evaluation | MITRA-CLINSAFE* | UNVERIFIED; independent evaluator required |

## Verification status

No requirement in this traceability matrix has been implemented, tested, or verified. All requirement IDs are proposed future identifiers. All acceptance tests are future tests; none have been executed. Implementation requires explicit owner authorization and completion of all verification steps.
