# Source Quality

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a source assessment framework for research. Evaluates source credibility separately from claim correctness. Does not equate high-authority website with true claim; does not treat repeated syndication as independent corroboration.

## Source assessment considerations

| Factor | Consideration |
|--------|---------------|
| Primary vs secondary source | Primary sources preferred; secondary sources noted |
| Official documentation | Official vendor/project docs preferred for technical facts |
| Author expertise | Author/organization expertise in domain |
| Publication date | Recency relative to research topic |
| Directness of evidence | Direct statement vs interpretation vs inference |
| Reproducibility | Can findings be independently reproduced? |
| Conflicts of interest | Sponsorship, affiliations, commercial incentives |
| Independent corroboration | Multiple independent sources agreeing |
| Methodology | Research methodology described and sound |
| Source completeness | Complete source vs excerpt/summary |

## Credibility principles

1. **Primary vs secondary**: Primary sources (original research, official documentation) carry more weight than secondary sources (commentary, aggregation).
2. **Authority ≠ truth**: A high-authority website is not automatically correct; claims still require source verification.
3. **Syndication is not corroboration**: Several articles repeating the same original report are not independent corroboration; trace to the original source.
4. **Source dependence and citation chains**: Document how sources cite each other; avoid circular citation.
5. **Recency**: Publication date considered; outdated sources flagged.

## Evidence quality labels (non-numeric)

| Label | Meaning |
|-------|---------|
| Verified | Claim confirmed by retrieved source |
| Partially supported | Some aspects confirmed; others uncertain |
| Contradicted | Sources conflict on the claim |
| Unverified | No retrieved source confirms the claim |
| Outdated | Source publication date too old for topic |
| Access-restricted | Source exists but could not be retrieved |

## Source dependence documentation

- Document citation chains between sources.
- Flag sources that primarily cite each other (circular dependence).
- Prefer sources with independent primary evidence.

## Documentation-only boundary

No source quality assessor, credibility rater, or citation chain analyzer exists. All behavior is conceptual guidance inside Markdown only. No sources are assessed.

## Cross-references

- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry and trust classification.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence model.
- [CONTRADICTION_ANALYSIS.md](CONTRADICTION_ANALYSIS.md) — contradiction detection.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation verification.
