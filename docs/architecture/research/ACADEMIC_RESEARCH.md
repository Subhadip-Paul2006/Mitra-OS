# Academic Research

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design workflows for academic paper discovery, review, methodology extraction, citation tracking, and cross-paper comparison. Respects publisher access restrictions; does not assume all research papers are freely downloadable.

## Academic research workflow

```mermaid
flowchart TD
    Start[Academic research question] --> Discover[Paper discovery via academic metadata services]
    Discover --> Abstract[Abstract review]
    Abstract --> Prioritize[Prioritize relevant papers]
    Prioritize --> FullText[Full-text retrieval when authorized]
    FullText --> Method[Methodology extraction]
    Method --> Citations[Citation tracking]
    Citations --> Compare[Cross-paper comparison]
    Compare --> Gaps[Research gap identification]
    Gaps --> Report[Literature review report]
    FullText -->|Paywalled / unauthorized| Restricted[Marked access-restricted; abstract only]
    Restricted --> Report
```

## Academic workflows

| Workflow | Description |
|----------|-------------|
| Paper discovery | Search academic metadata services; public dataset catalogs |
| Abstract review | Review abstracts; filter by relevance |
| Full-text retrieval | When authorized; respect publisher restrictions |
| Methodology extraction | Extract research methodology, datasets, limitations |
| Citation tracking | Track citations between papers; citation chains |
| Dataset references | Identify referenced datasets |
| Reproducibility assessment | Assess reproducibility of methods |
| Cross-paper comparison | Compare findings across papers |
| Research gap identification | Identify underexplored areas |

## Access considerations

- Evaluate official academic metadata services where appropriate.
- Respect publisher access restrictions.
- Do not assume all papers freely downloadable.
- Paywalled papers marked access-restricted; abstract-level research continues.

## Documentation-only boundary

No academic research engine, paper discovery, or methodology extractor exists. All behavior is conceptual guidance inside Markdown only. No papers are retrieved.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — academic research profile.
- [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — academic search services.
- [TECHNICAL_RESEARCH.md](TECHNICAL_RESEARCH.md) — technical research.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — literature review reports.
