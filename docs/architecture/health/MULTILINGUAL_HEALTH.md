# Multilingual Health Interaction — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design multilingual health interaction integrated with Phase 05 voice architecture. Supported languages: English, Hindi, Bengali. Addresses medical terminology, code-switching, speech recognition errors, medication-name ambiguity, number and dosage recognition, confirmation prompts, accessibility, and low-confidence transcription.

## Supported languages

| # | Language | Code | Status |
|---|----------|------|--------|
| 1 | English | en | Primary |
| 2 | Hindi | hi | Supported |
| 3 | Bengali | bn | Supported |

All language support claims are UNVERIFIED. No speech recognition or translation model is committed to.

## Multilingual health considerations

| # | Consideration | Description |
|---|---------------|-------------|
| 1 | Medical terminology | Medical terms handled carefully in each language; no assumption of clinical accuracy |
| 2 | Code-switching | Support for mixed-language input (e.g., Hindi-English, Bengali-English) |
| 3 | Speech recognition errors | Low-confidence transcriptions flagged for user review |
| 4 | Medication-name ambiguity | Medication names may be ambiguous across languages; human confirmation required |
| 5 | Number and dosage recognition | Dosage numbers recognized with low confidence flagged; human confirmation before schedule changes |
| 6 | Confirmation prompts | Confirmation prompts in user's language before medication-related schedule modifications |
| 7 | Accessibility | Voice accessibility for health interaction |
| 8 | Low-confidence transcription | Low-confidence transcriptions not used for medication decisions without verification |

## Key rules

1. **Human confirmation before medication changes.** Any medication-related schedule modification requires explicit human confirmation in the user's language, regardless of language.
2. **No assumption of clinical reliability from fluency.** Multilingual model fluency does not establish clinical reliability. All health information in all languages carries the same uncertainty communication and source provenance requirements.
3. **Medication-name ambiguity.** Medication names are treated as ambiguous across languages; users confirm medication names before schedules are created.
4. **Dosage recognition.** Dosage numbers and schedules require human confirmation; low-confidence dosage recognition is flagged.
5. **Speech recognition errors.** Low-confidence transcriptions are not acted upon without user review.

## Multilingual health interaction flow (Mermaid)

```mermaid
flowchart TD
    U[User speaks in EN/HI/BN] --> STT[Speech recognition]
    STT -->|Low confidence| Flag[Flag transcription for review]
    STT -->|High confidence| Classify[Classify health request]
    Flag --> UserReview[User reviews and corrects transcription]
    UserReview --> Classify
    Classify -->|Medication-related| MedConfirm[Human confirmation in user language]
    Classify -->|General info| Info[Retrieve authoritative source info]
    MedConfirm -->|Confirmed| MedAction[Create/update user-entered reminder]
    MedConfirm -->|Declined| MedDecline[Decline]
    Info --> Lang[Present in user language]
    Lang --> Uncertainty[Communicate uncertainty + source provenance]
    Uncertainty --> Disclaimer[Disclaimer: not medical advice]
```

## Integration with Phase 05

Multilingual health builds on Phase 05 Voice Architecture:
- Voice architecture (unified voice subsystem, 18 invariants).
- Audio capture (Windows audio capture, device lifecycle).
- Speech recognition gateway (STT gateway, unified recognition contract, failover).
- Multilingual interaction (EN/HI/BN, code-switching, language detection).
- Speech generation gateway (TTS gateway, streaming, interruption, fallback).
- Voice security (13 threats + controls, consent, deletion).
- Offline voice (offline capability matrix, fallback behavior).

All Phase 05 voice/model/language claims are UNVERIFIED.

## Documentation-only boundary

Multilingual health interaction is proposed architecture documentation. No multilingual health system is implemented. No speech recognition or translation is performed. No real voice data is collected. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Speech recognition engine selection — UNVERIFIED.
- Language pack availability and quality — UNVERIFIED.
- Medication-name disambiguation across languages — UNVERIFIED; requires clinical safety review.
- Low-confidence transcription thresholds — UNVERIFIED.
