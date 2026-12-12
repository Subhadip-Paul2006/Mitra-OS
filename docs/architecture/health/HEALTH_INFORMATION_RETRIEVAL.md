# Health Information Retrieval — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design health information retrieval with source provenance. Integrates with Phase 07 Research Architecture. The source hierarchy favors appropriate authoritative medical and public-health sources. Citations are never fabricated.

## Source hierarchy (proposed, in priority order)

| # | Source type | Examples | Status |
|---|-------------|----------|--------|
| 1 | World Health Organization (WHO) | WHO guidelines, fact sheets | UNVERIFIED |
| 2 | Relevant government health agencies | National/public health agency guidance | UNVERIFIED |
| 3 | Official clinical guidelines | Recognized clinical practice guidelines | UNVERIFIED |
| 4 | Recognized medical organizations | Professional medical societies | UNVERIFIED |
| 5 | Official medication information | Regulator-approved medication information | UNVERIFIED |

No search provider is selected. All source integrations are UNVERIFIED. No assumption is made that unrestricted free search APIs exist.

## Retrieval requirements

| # | Requirement | Description |
|---|-------------|-------------|
| 1 | Authoritative source preference | Retrieval favors sources at the top of the source hierarchy |
| 2 | Publication date | Record publication date for each cited source |
| 3 | Jurisdiction | Record jurisdiction for each source (relevant to medical guidance applicability) |
| 4 | Source provenance | Record where each piece of health information originated |
| 5 | Evidence limitations | Communicate evidence limitations for each source |
| 6 | Guideline currency | Indicate whether a guideline is current (where known) |
| 7 | Citation handling | Cite sources in health information responses; never fabricate citations |
| 8 | Contradictory sources | Present contradictory sources transparently; do not suppress conflict |
| 9 | No diagnosis | Retrieved information is general educational information, not diagnosis |
| 10 | Uncertainty communication | Communicate uncertainty when sources conflict or are unavailable |

## Source provenance record (illustrative)

| Field | Description |
|-------|-------------|
| source_id | Unique source identifier |
| source_type | WHO / government agency / clinical guideline / medical organization / medication information |
| name | Source name |
| publication_date | Publication date |
| jurisdiction | Jurisdiction |
| url | Source URL (where applicable) |
| retrieved_at | Retrieval timestamp |
| evidence_limitations | Evidence limitations noted |
| guideline_currency | Current / outdated / unknown |
| citation_format | Citation format used |

## Integration with Phase 07

Health information retrieval builds on Phase 07 Research Architecture:
- Source provenance (17-field registry, lifecycle, dedup).
- Evidence model (claim → evidence → source, validation state machine).
- Source quality (10-factor assessment, credibility principles).
- Citation verification (7 checks, verification workflow).
- Contradiction analysis (8 categories, resolution workflow).
- Retrieval routing (5-mode hierarchy, fallback flowcharts).
- Search provider abstraction (provider contracts, source evaluation checklist).

No search provider is committed to. All provider integrations are UNVERIFIED.

## Health information response format (proposed)

Each health information response includes:
- General educational information from authoritative sources.
- Source citation(s) with publication date and jurisdiction.
- Evidence limitations and guideline currency.
- Uncertainty communication where sources conflict or are unavailable.
- A disclaimer that the information is not medical advice and not a diagnosis.
- Encouragement to consult a qualified clinician for personal medical decisions.

## Documentation-only boundary

Health information retrieval is proposed architecture documentation. No retrieval system is implemented. No search provider is selected. No real health information is retrieved. No citations are generated. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Search provider selection — none committed; all UNVERIFIED.
- Authoritative source list and jurisdiction — UNVERIFIED.
- Citation format and verification workflow — UNVERIFIED.
- Contradiction resolution for medical sources — UNVERIFIED.
