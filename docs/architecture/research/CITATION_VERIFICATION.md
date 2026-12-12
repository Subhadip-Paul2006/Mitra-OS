# Citation Verification

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a citation manager for research. Every citation corresponds to a retrieved source. Never generates citations solely from model memory.

## Citation manager fields

| Field | Description |
|-------|-------------|
| Citation ID | Globally unique citation identity |
| Source ID | Reference to source registry entry |
| URL | Source URL |
| Document section | Section within source |
| Page number | Page number for paginated documents |
| Line range | Line range for text sources |
| Evidence snippet | Verbatim excerpt supporting the citation |
| Claim relationship | Which claim this citation supports |
| Retrieval timestamp | When source was retrieved |
| Access restrictions | Any access restrictions on source |

## Supported output formats

- Inline citations.
- Source lists.
- Research notes.
- Evidence tables.
- Bibliographies.
- Structured source catalogs.

## Citation verification workflow

```mermaid
flowchart TD
    Report[Research report draft] --> ExtractCite[Extract citation IDs]
    ExtractCite --> CiteExists[Citation exists in source registry?]
    CiteExists -- No --> Missing[Missing citation; flag to user]
    CiteExists -- Yes --> CiteMatch[Citation matches source?]
    CiteMatch -- No --> Mismatch[Citation-source mismatch; flag]
    CiteMatch -- Yes --> ClaimSupport[Claim supported by source?]
    ClaimSupport -- No --> Unsupported[Unsupported claim; flag]
    ClaimSupport -- Yes --> LinkCheck[Link integrity checkable?]
    LinkCheck -- Yes --> Freshness[Source freshness check]
    LinkCheck -- No --> Note[Link not checkable; note]
    Freshness --> QuoteCheck[Quotation accuracy check]
    QuoteCheck --> Verified[Citation verified]
    Missing --> Report
    Mismatch --> Report
    Unsupported --> Report
    Note --> Report
```

## Citation verification checks

| Check | Description |
|-------|-------------|
| Citation existence | Citation ID present in source registry |
| Citation-source matching | Citation URL/section matches source |
| Claim support | Source actually supports the cited claim |
| Link integrity | Source URL still accessible (where checkable) |
| Source freshness | Retrieval timestamp still current |
| Quotation accuracy | Evidence snippet matches source verbatim |
| Source access restrictions | Any access restrictions noted |

## Validation rules

- Never generate citations solely from model memory.
- Every citation ID must resolve to a source registry entry.
- Every evidence snippet must be a verbatim excerpt from the source.
- Citations flagged as unverified are not silently used as fact.

## Documentation-only boundary

No citation manager, citation verifier, or bibliography generator exists. All behavior is conceptual guidance inside Markdown only. No citations are generated or verified.

## Cross-references

- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence model and claim relationships.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry and citation locators.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source credibility.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — report output with citations.
