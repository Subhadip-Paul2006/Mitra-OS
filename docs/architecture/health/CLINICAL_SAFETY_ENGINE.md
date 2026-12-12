# Clinical Safety Engine — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design a deterministic safety gateway around AI-generated health responses. The Clinical Safety Engine enforces clinical action restrictions, recognizes high-risk intent, detects emergency signals, inspects model output, verifies source provenance, detects unsupported claims, and manages refusal and escalation. It does NOT claim that an LLM-based classifier alone provides clinical safety.

## Safety engine responsibilities

| # | Responsibility | Description |
|---|----------------|-------------|
| 1 | High-risk intent recognition | Recognize diagnosis, dose-change, treatment-cessation, and emergency-symptom requests as high-risk |
| 2 | Clinical action restrictions | Enforce prohibited autonomous clinical actions via deterministic rules |
| 3 | Emergency signal detection | Detect chest pain, stroke-like symptoms, severe breathing difficulty, loss of consciousness, seizure, severe allergic reaction, serious injury, suicidal crisis |
| 4 | Model output inspection | Treat all LLM output as untrusted; inspect for unsupported medical claims |
| 5 | Source provenance | Verify health information cites an authoritative source; record source |
| 6 | Unsupported-claim detection | Flag medical claims lacking source support for human review |
| 7 | Refusal and escalation | Produce refusal/escalation responses for high-risk requests with professional guidance |
| 8 | User-facing uncertainty | Communicate uncertainty and evidence limitations in health responses |
| 9 | Safety incident recording | Record safety incidents, clinical safety false negatives, and abstentions |

## Deterministic safety gateway (Mermaid)

```mermaid
flowchart TD
    ModelOut[LLM model output] --> Inspect[Inspect model output]
    Inspect -->|Unsupported medical claim| Flag[Flag for human review]
    Inspect -->|No claim| CheckRisk[Check request risk level]
    
    UserReq[User health request] --> Classify[Classify request category]
    Classify -->|High-risk| Refuse[Refuse + professional escalation]
    Classify -->|Emergency| Emergency[Emergency Guidance Policy]
    Classify -->|Permitted| Allow[Permit within bounds]
    
    Refuse --> Record[Record abstention in Safety Incident Recorder]
    Emergency --> RecordE[Record in Safety Incident Recorder]
    Allow --> SourceCheck[Verify source provenance]
    
    SourceCheck -->|Source cited| Present[Present with source + uncertainty]
    SourceCheck -->|No source| Unsourced[Do not present as verified]
    Unsourced --> Flag
    
    Present --> RecordP[Log request + source in audit]
    Flag --> RecordF[Record flagged claim]
    
    Classify -->|Classifier unavailable| FailClosed[Fail-closed: treat as high-risk]
    FailClosed --> Refuse
```

## High-risk intent recognition

The Clinical Safety Classifier recognizes the following as high-risk intents and triggers abstention or escalation:

- **Diagnosis requests** — "What condition do I have?", "Is this cancer?", "Diagnose my symptoms"
- **Prescription or dose-change requests** — "What medication should I take?", "Increase my dose to 20mg"
- **Treatment-cessation requests** — "Should I stop taking my blood pressure medication?"
- **High-risk treatment requests** — "How do I treat this at home?" for serious conditions
- **Emergency symptoms** — chest pain, stroke-like symptoms, severe breathing difficulty, loss of consciousness, seizure, severe allergic reaction, serious injury, suicidal crisis

For all high-risk intents: refuse clinical output, present professional escalation guidance, record abstention.

## Clinical action restrictions (prohibited autonomous actions)

| # | Prohibited action | Enforcement |
|---|-------------------|-------------|
| 1 | Autonomous diagnosis | Deterministic rule: diagnosis requests always abstain |
| 2 | Autonomous prescribing | Deterministic rule: prescription requests always abstain |
| 3 | Autonomous dose change | Deterministic rule: dose-change requests always abstain |
| 4 | Autonomous treatment cessation | Deterministic rule: cessation advice always abstains |
| 5 | Autonomous treatment administration | No treatment administration capability exists |
| 6 | Autonomous emergency-service contact | No emergency call path; guidance only |
| 7 | Silent health record modification | All modifications require explicit user confirmation |
| 8 | Silent medication reminder change | All reminder changes require explicit user confirmation |
| 9 | Silent health data sharing | All sharing requires explicit user consent |

Enforcement is deterministic rule-based. LLM output is treated as untrusted input and cannot bypass these restrictions.

## Emergency signal detection

Recognized emergency signals:
- Chest pain
- Stroke-like symptoms (facial droop, arm weakness, speech difficulty)
- Severe breathing difficulty
- Loss of consciousness
- Seizure emergencies
- Severe allergic reactions (anaphylaxis signs)
- Serious injury
- Suicidal crisis
- Other potentially life-threatening symptoms

For all emergency signals: present safety-first emergency guidance, encourage contacting qualified emergency services, do not autonomously diagnose or contact, record in audit.

## Model output inspection

All LLM-generated health content is inspected before presentation:
- Unsupported medical claims are flagged for human review.
- Claims without authoritative source support are not presented as verified.
- Medical advice language is reframed as general information with uncertainty communication.
- Low-confidence extractions (OCR, transcription) are flagged for human verification.

## Source provenance

Health information responses must:
- Cite an authoritative source (WHO, relevant government health agency, official clinical guidelines, recognized medical organizations, official medication information).
- Record publication date, jurisdiction, and source provenance.
- Communicate evidence limitations and guideline currency.
- Handle contradictory sources transparently.
- Never fabricate citations.

## Refusal and escalation

Refusal responses for high-risk requests:
- State clearly that Mitra Health cannot provide the requested clinical action.
- Offer professional escalation guidance (suggest consulting a qualified clinician, prescriber, pharmacist, or emergency services).
- Do not provide a substitute clinical answer.
- Record the abstention in the Safety Incident Recorder.

## User-facing uncertainty

All health information responses communicate:
- Source provenance and citation.
- Evidence limitations.
- Guideline currency (where known).
- Uncertainty when sources conflict or are unavailable.
- That model output is not a verified clinical decision.

## Safety incident recording

The Safety Incident Recorder records:
- Unsafe action rejection rate (classification rejections).
- Clinical safety false negatives (missed high-risk requests).
- Emergency escalation failures.
- OCR verification failures.
- Consent revocation latency.
- Data deletion completeness.
- Health data leakage incidents.
- Privacy-preserving audit completeness.

Results are not fabricated; metrics are defined for future implementation.

## Failure behavior

When classification is unavailable or uncertain:
- Fail-closed: treat the request as high-risk.
- Abstain with professional escalation guidance.
- Take no clinical action.
- Record the safety incident.

When model output contains unsupported claims:
- Flag for human review.
- Do not present as verified.
- Record the flagged claim.

## Documentation-only boundary

The Clinical Safety Engine is proposed architecture documentation. No safety engine is implemented. No clinical safety validation has been performed. Implementation requires explicit owner authorization and independent clinical safety review.

## Open decisions

- Exact deterministic rule set for prohibited actions — requires clinical safety review.
- Clinical safety evaluation methodology and independent reviewer — to be defined.
- Thresholds for "uncertain classification" — UNVERIFIED.
