# Health Model Routing — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define health model routing, reusing Phase 03's model gateway. Evaluate model classes for general explanation, document summarization, OCR, speech recognition, translation, and information retrieval. Do not assume a medical-domain model is clinically validated for this application. No live inference is performed during this phase.

## Integration with Phase 03

Health model routing reuses Phase 03 AI Intelligence Architecture:
- Intelligence gateway (unified gateway responsibilities and contracts).
- Model capability registry (capability taxonomy, registration lifecycle).
- Model routing (routing pipeline, hard-eligibility filters, scoring workflow).
- Specialized routing (eight routing profiles, medical routing).
- Provider architecture (provider abstraction hierarchy, candidate provider research — all UNVERIFIED).
- Credential management (credential lifecycle, DPAPI candidate storage, opaque references).
- Quota management (free-tier quota eligibility, exhaustion, rate-limit recovery).
- Provider resilience (circuit breaker, failover, bounded retries).
- Structured outputs (response validation pipeline, tool-call sequence).
- Local inference (llama.cpp/Candle/ONNX evaluation, hardware profiles, load/unload — all UNVERIFIED).

No model is selected or committed to. All provider/model claims are UNVERIFIED.

## Model classes for health (proposed)

| # | Model class | Purpose | Clinical validation assumed? |
|---|-------------|---------|------------------------------|
| 1 | General explanation | General health information explanation | No |
| 2 | Document summarization | Summarize health documents | No |
| 3 | OCR | Text extraction from prescription images/labels | No |
| 4 | Speech recognition | Health voice interaction transcription | No |
| 5 | Translation | Multilingual health interaction (EN/HI/BN) | No |
| 6 | Information retrieval | Health information source retrieval | No |

No medical-domain model is assumed to be clinically validated for this application. All model outputs are treated as untrusted input.

## Model admission criteria (proposed)

| # | Criterion | Description |
|---|-----------|-------------|
| 1 | Capability | Model capable of the assigned task class |
| 2 | Privacy | Model does not require transmission of raw health data without consent |
| 3 | Data residency | Model deployment respects data residency considerations |
| 4 | Offline capability | Model supports offline operation where required |
| 5 | Cloud opt-in | Cloud model use requires explicit user opt-in |
| 6 | Version tracking | Model version tracked for reproducibility |
| 7 | Output restrictions | Model output restricted to general information; no diagnosis/prescribing |
| 8 | Safety evaluation | Model subject to independent clinical safety evaluation |

## Routing constraints

- Hard eligibility filters (capability, privacy, free-tier, quota, provider health, context compatibility, authorization) gate all routing before scoring.
- No paid fallback, no automatic billing activation, no quota circumvention.
- Fail-closed when free-tier eligibility cannot be established.
- Medical data is never transmitted to free AI providers without explicit consent.
- Sensitive data filtered before provider transmission (Phase 03 context management).

## Data residency and cloud opt-in

- Health data is kept local by default.
- Cloud model use requires explicit user opt-in and consent.
- Data residency considerations documented per deployment jurisdiction.
- No health data transmitted without explicit user consent.

## Version tracking

- Model versions tracked for each model class.
- Version changes require re-evaluation of safety and capability.
- Output restrictions applied per model version.

## Output restrictions

- Model output is treated as untrusted input.
- Model output cannot bypass the Clinical Safety Engine.
- Model output cannot modify health records, medication schedules, or appointments without explicit user confirmation.
- Model output is labeled "unverified inference" where applicable.
- No diagnosis, prescribing, or treatment advice from model output.

## Safety evaluation

- Independent clinical safety evaluation required before any model is used for health interaction.
- Evaluation requirements documented but not performed in this phase.
- Model outputs subject to the Clinical Safety Engine (refusal, escalation, incident recording).

## Documentation-only boundary

Health model routing is proposed architecture documentation. No model routing is implemented. No model is selected. No live inference is performed. Implementation requires explicit owner authorization and independent clinical safety evaluation.

## Open decisions

- Model selection — none committed; all UNVERIFIED.
- Local inference hardware profile fit for 4 GB devices — UNVERIFIED.
- Cloud opt-in consent flow — UNVERIFIED.
- Independent clinical safety evaluator — to be defined.
