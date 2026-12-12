# Medical Document Processing — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design pipelines for processing health documents: prescription images, laboratory reports, discharge summaries, appointment notes, medical PDFs, and medication packaging information. All processing requires authorized ingestion and human verification. Uncertain OCR is never automatically converted into medication instructions.

## Supported document types

| # | Document type | Examples |
|---|---------------|----------|
| 1 | Prescription images | Prescription photos, medication packaging labels |
| 2 | Laboratory reports | Lab result PDFs, blood work reports |
| 3 | Discharge summaries | Hospital discharge summaries |
| 4 | Appointment notes | Clinician visit notes, appointment summaries |
| 5 | Medical PDFs | General medical documents, referral letters |
| 6 | Medication packaging information | Medication box labels, inserts |

## 10-stage processing pipeline

```mermaid
flowchart TD
    A[1. Authorized ingestion] --> B[2. File type verification]
    B --> C[3. Malware and document safety screening]
    C --> D[4. OCR or text extraction]
    D --> E[5. Extraction confidence assessment]
    E --> F[6. Sensitive-data handling]
    F --> G[7. Human verification]
    G --> H[8. Structured storage]
    H --> I[9. Provenance preservation]
    I --> J[10. User-facing explanation]
```

| # | Stage | Description | Gate |
|---|-------|-------------|------|
| 1 | Authorized ingestion | User explicitly authorizes document import; consent recorded | User consent |
| 2 | File type verification | Verify file type is a supported health document type | Supported type |
| 3 | Malware and document safety screening | Screen for malicious content; reject unsafe files | Safety pass |
| 4 | OCR or text extraction | Extract text from images/PDFs using OCR or text extraction | Extraction complete |
| 5 | Extraction confidence assessment | Assess OCR/extraction confidence; flag low-confidence results | Confidence threshold |
| 6 | Sensitive-data handling | Identify and handle sensitive health data per consent | Consent verified |
| 7 | Human verification | User verifies extracted content, especially medication-related | User confirmation |
| 8 | Structured storage | Store verified content in health vault with provenance | Storage success |
| 9 | Provenance preservation | Record source document, extraction method, confidence, timestamp | Provenance recorded |
| 10 | User-facing explanation | Present extracted content to user with uncertainty and source | Explanation presented |

## Key rules

1. **No automatic medication conversion.** Uncertain OCR extraction is never automatically converted into medication instructions, schedules, or doses. Low-confidence extractions are flagged for human verification.
2. **Human verification required.** Medication-related extracted content requires explicit human verification before storage or use in reminders.
3. **Provenance preserved.** Every extracted item records the source document, extraction method, confidence score, and timestamp.
4. **Sensitive data handled per consent.** Health data is only processed and stored with explicit user consent.
5. **Unsafe files rejected.** Documents failing malware/safety screening are rejected and not processed.
6. **Confidence communicated.** Users see extraction confidence and uncertainty alongside extracted content.

## Confidence handling

| Confidence level | Action |
|------------------|--------|
| High | Present to user with source; human verification still recommended for medication content |
| Medium | Flag for user review; present with uncertainty |
| Low | Do not use for medication instructions; require human verification or reject |
| Failed | Reject document; notify user; offer re-submission |

## Integration with other phases

- **Phase 04 Memory**: memory admission pipeline (8 stages) for ingestion; structured storage in health vault; restricted medical memory domain.
- **Phase 03 AI Intelligence**: structured output validation; sensitive-data routing (medical data never transmitted to free AI providers).
- **Phase 10 Windows**: file system integration for document import; workspace boundary enforcement.
- **Phase 11 Health Data Vault**: encrypted storage; access control; audit logging.
- **Phase 11 Health Memory**: provenance and confidence labeling; memory categories.

## Documentation-only boundary

Medical document processing is proposed architecture documentation. No processing pipeline is implemented. No real documents are processed. No OCR is performed. No real health data is stored. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- OCR engine selection and local inference fit — UNVERIFIED.
- Malware/document safety screening approach — UNVERIFIED.
- Confidence thresholds for medication content — requires clinical safety review; UNVERIFIED.
- Supported file formats and size limits — UNVERIFIED.
