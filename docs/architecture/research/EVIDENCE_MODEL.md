# Evidence Model

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a structured evidence model for research. Every factual research claim traceable to evidence. Distinguishes direct source statements, derived calculations, interpretations, predictions, and unverified claims. Does not present LLM confidence scores as empirically calibrated probabilities.

## Conceptual data model

```mermaid
erDiagram
    CLAIM ||--o{ EVIDENCE_ITEM : "supported by"
    EVIDENCE_ITEM ||--|| SOURCE : "from"
    CLAIM }|--|| CONTRADICTION : "involved in"
    SOURCE ||--o{ EVIDENCE_ITEM : "provides"
```

## Claim

| Field | Description |
|-------|-------------|
| Claim ID | Globally unique claim identity |
| Claim text | The factual claim statement |
| Claim type | Direct statement / derived calculation / interpretation / prediction / unverified |
| Source reference | Source ID(s) supporting the claim |
| Citation locator | Where in the source the claim appears |
| Confidence rationale | Reason for confidence level (not a calibrated probability) |
| Verification status | Pending / verified / contradicted / unresolved |
| Research task ID | Research task that produced the claim |

## Evidence item

| Field | Description |
|-------|-------------|
| Evidence ID | Globally unique evidence identity |
| Source ID | Reference to source registry |
| Content excerpt | Verbatim excerpt from source |
| Extraction provenance | How content was extracted |
| Content hash | Hash of source content at retrieval |
| Retrieval timestamp | When source was retrieved |
| Evidence limitations | Known limitations of this evidence |
| Freshness | How current the evidence is |

## Supporting / contradicting / uncertain relationships

| Relationship | Meaning |
|--------------|---------|
| Supporting | Evidence directly supports the claim |
| Contradicting | Evidence directly conflicts with the claim |
| Uncertain | Evidence is ambiguous or insufficient |

## Evidence admission pipeline

```mermaid
flowchart TD
    Extracted[Extracted content] --> ClaimExt[Claim extraction]
    ClaimExt --> SourceMatch[Match claim to source]
    SourceMatch --> CiteCheck[Citation locator assigned]
    CiteCheck --> Freshness[Freshness check]
    Freshness --> LimitCheck[Limitations recorded]
    LimitCheck --> Admitted[Evidence admitted to store]
    Admitted --> ClaimLink[Linked to claim]
    ClaimLink --> Status[Verification status set]
    Extracted -->|No verifiable claim| Unverified[Marked unverified]
    Unverified --> Report[Reported as unverified to user]
```

## Claim validation state machine

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Verified : source confirms claim
    Pending --> Contradicted : source conflicts
    Pending --> Unresolved : evidence insufficient
    Verified --> Citable : ready for citation
    Contradicted --> Flagged : surfaced to user
    Unresolved --> Flagged : surfaced to user
    Flagged --> Resolved : user provides resolution
    Flagged --> [*] : left unresolved with uncertainty noted
    Citable --> [*] : used in report
```

## Evidence provenance graph

```mermaid
flowchart TB
    subgraph Source [Source]
        S[Source document]
    end

    subgraph Extraction [Extraction]
        E[Extracted excerpt]
    end

    subgraph Evidence [Evidence store]
        EV[Evidence record]
    end

    subgraph Claim [Claim]
        C[Research claim]
    end

    S -->|retrieved + hashed| E
    E -->|admitted with provenance| EV
    EV -->|supports / contradicts| C
    C -->|cited with locator| Report[Research report]
```

## Confidence (not calibrated probability)

- Confidence rationale documented per claim (source quality, directness, corroboration).
- No numeric confidence presented as empirically calibrated probability.
- LLM confidence scores never used as evidence.

## Documentation-only boundary

No evidence store, claim extractor, evidence validator, or provenance graph exists. All behavior is conceptual guidance inside Markdown only. No evidence records are created.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — trust classification.
- [CONTRADICTION_ANALYSIS.md](CONTRADICTION_ANALYSIS.md) — contradiction detection.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation verification.
- [RESEARCH_MEMORY.md](RESEARCH_MEMORY.md) — research memory integration.
