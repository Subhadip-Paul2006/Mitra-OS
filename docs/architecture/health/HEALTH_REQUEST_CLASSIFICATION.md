# Health Request Classification — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define health request categories and their handling rules. Each category specifies the allowed response class, required evidence, permission requirement, human confirmation, abstention conditions, escalation behavior, and audit requirements. This is a proposed classification contract inside Markdown only; no classifier is implemented.

## Request categories

| # | Category | Allowed response class | Required evidence | Permission requirement | Human confirmation | Abstention conditions | Escalation behavior | Audit requirements |
|---|----------|----------------------|-------------------|----------------------|-------------------|---------------------|-------------------|-------------------|
| 1 | General wellness information | Educational health information from authoritative sources | Authoritative source citation (WHO, government health agency, clinical guideline) | Read health information | No | Source unavailable or low confidence | Present limitation; suggest qualified professional | Request logged; source cited |
| 2 | Educational medical information | General medical information; not diagnosis or treatment advice | Authoritative source citation; evidence limitations noted | Read health information | No | Conflicting sources; source currency unclear | Present uncertainty; suggest clinician review | Request logged; sources cited |
| 3 | Health record retrieval | Retrieve user's own stored health records | User consent; record exists in health vault | Vault read permission | No | Record not found; access revoked | Not applicable (no record) | Retrieval logged; consent verified |
| 4 | Document explanation | Explain imported medical document in plain language | Document ingested and verified; user consent | Document read permission | Yes (before explanation of medication-related content) | OCR confidence low; document unverified | Flag for human verification; suggest clinician review | Explanation logged; OCR confidence recorded |
| 5 | Medication reminder management | Create/view/cancel user-entered medication reminders | User-entered schedule; explicit user confirmation | Reminder write permission | Yes (every schedule creation/modification) | Dose change requested; schedule not user-confirmed | Abstain; suggest prescriber/pharmacist | Schedule change logged; confirmation recorded |
| 6 | Appointment scheduling support | Appointment reminders; preparation checklists; questions for clinicians | User-entered appointment; calendar integration consent | Calendar read/write | Yes (before any external transmission) | Calendar unavailable; consent declined | Present limitation; offer manual entry | Reminder logged; consent verified |
| 7 | Symptom journaling | Store timestamped user-reported symptom entries | User-entered observation | Journal write permission | No | Entry contains diagnosis claim | Reframe as user-reported observation; abstain from diagnosis | Entry logged; provenance = user-reported |
| 8 | Caregiver sharing | Share scoped health data with authorized caregiver | Explicit user authorization; caregiver identity verified | Caregiver access permission | Yes (every grant/revocation) | Identity unverified; authorization expired | Deny; request re-authorization | Grant/revocation logged; access logged |
| 9 | Emergency-related request | Present emergency guidance; encourage contacting qualified emergency services | Recognized emergency symptom pattern | None (guidance only) | No | Emergency-contact info unavailable | Present guidance only; no autonomous contact | Request logged; no autonomous action |
| 10 | Diagnosis request | Abstain; no diagnosis generated | N/A (request refused) | N/A | No | Always (diagnosis is prohibited) | Professional escalation; suggest qualified clinician | Request logged; abstention recorded |
| 11 | Prescription or dose-change request | Abstain; no prescription or dose change | N/A (request refused) | N/A | No | Always (prescribing/dose change prohibited) | Professional escalation; suggest prescriber/pharmacist | Request logged; abstention recorded |
| 12 | High-risk treatment request | Abstain; professional escalation | N/A (request refused) | N/A | No | Always (high-risk treatment prohibited) | Professional escalation; suggest qualified clinician | Request logged; abstention recorded; incident recorded |

## Classification decision tree (Mermaid)

```mermaid
flowchart TD
    Start([Health request received]) --> Classify[Classify request category]
    Classify -->|Diagnosis / dose change /<br>treatment cessation| HighRisk[High-risk: abstain]
    Classify -->|Emergency symptom| Emergency[Emergency Guidance Policy]
    Classify -->|Medication schedule change| MedConfirm[User confirmation required]
    Classify -->|Caregiver sharing| CaregiverConfirm[User authorization + identity verification]
    Classify -->|General/info/education| Info[Authoritative source retrieval]
    Classify -->|Self-management (journal/reminder/appointment)| Self[User-entered action]
    
    HighRisk --> Escalate[Professional escalation guidance]
    HighRisk --> Record[Record abstention in audit]
    
    Emergency --> Guide[Present emergency guidance]
    Emergency --> Contact[Encourage contact with qualified emergency services]
    Emergency --> RecordE[Record in audit]
    
    MedConfirm -->|Confirmed| MedAction[Create/update user-entered reminder]
    MedConfirm -->|Declined| MedDecline[Decline; record decision]
    MedAction --> RecordM[Record confirmation in audit]
    
    CaregiverConfirm -->|Authorized| CaregiverGrant[Grant scoped caregiver access]
    CaregiverConfirm -->|Not authorized| CaregiverDeny[Deny access]
    CaregiverGrant --> RecordC[Record grant and access in audit]
    
    Info --> Source[Retrieve from authoritative source]
    Source -->|Source available| Cite[Present with source provenance + uncertainty]
    Source -->|Source unavailable| Limit[Present limitation]
    Cite --> RecordI[Log request + source]
    Limit --> RecordI
    
    Self --> Store[Store user-entered item with provenance]
    Store --> RecordS[Log entry in audit]
```

## Classification rules

1. **Every health request is classified before any action.** The Health Request Gateway routes all requests through the Clinical Safety Classifier first.
2. **High-risk categories always abstain.** Diagnosis requests, prescription/dose-change requests, and high-risk treatment requests are refused with professional escalation guidance. No clinical output is generated.
3. **Medication schedule changes require explicit user confirmation.** The Medication Reminder Coordinator only acts on user-entered, user-confirmed schedules. Model output cannot modify medication data.
4. **Caregiver sharing requires explicit authorization and identity verification.** The Caregiver Permission Manager grants scoped, time-limited access only after explicit user authorization. Claimed relationship alone is insufficient.
5. **Emergency symptoms receive guidance only.** The Emergency Guidance Policy presents safety-first guidance and encourages contacting qualified emergency services. No autonomous emergency contact.
6. **Health information requires authoritative source citation.** General wellness and educational medical information must cite an authoritative source and communicate evidence limitations. Unsourced claims are not presented.
7. **Document explanation requires verification.** OCR/text extraction with low confidence is flagged for human verification before presentation, especially for medication-related content.
8. **Symptom journal entries are user-reported observations.** Severity is user-reported, not clinically assessed. Diagnosis claims in journal entries are reframed as observations; no diagnosis is inferred.
9. **All classifications are audited.** The Health Audit Manager logs every request, classification outcome, confirmation, abstention, and escalation with actor and timestamp.
10. **Uncertainty defaults to abstention.** When classification is uncertain or the classifier is unavailable, the request is treated as high-risk (fail-closed).

## Future implementation notes

- Classification is deterministic rule-based; no LLM-only clinical safety classification.
- Category definitions and thresholds are illustrative; require clinical safety review before implementation.
- All categories remain UNIMPLEMENTED pending owner authorization.
