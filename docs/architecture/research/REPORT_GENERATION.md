# Report Generation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design output contracts for research reports. Defines report types, required fields, and export formats. Does not implement document exporters.

## Output contracts

| Report type | Use case |
|-------------|----------|
| Quick factual answer | Single factual question |
| Comparison table | Multi-source comparison |
| Research briefing | Deep research summary |
| Technical report | Technical research findings |
| Academic literature review | Academic research synthesis |
| Market research report | Market research findings |
| Evidence matrix | Investigative comparison |
| Source catalog | List of sources with provenance |

## Required report fields

| Field | Description |
|-------|-------------|
| Title | Report title |
| Objective | Research question |
| Scope | What was / was not covered |
| Methodology | Retrieval and validation approach |
| Findings | Research findings |
| Evidence | Evidence records with citations |
| Citations | Citation list with source references |
| Uncertainty | Unresolved contradictions / unverified claims |
| Limitations | Research limitations |
| Research timestamp | When research was performed |
| Appendix | Supporting material |
| Export metadata | Format, version, generator |

## Export formats (interface only)

| Format | Description |
|--------|-------------|
| PDF export | Printable report |
| DOCX export | Editable document |
| Markdown export | Markdown source |
| JSON export | Structured data |

## Uncertainty in reports

- Reports include an "uncertainty" section for unresolved contradictions.
- Unverified claims marked as such; not presented as fact.
- Partial reports clearly marked with stopping reason.

## Documentation-only boundary

No report generator, exporter, or output formatter exists. All behavior is conceptual guidance inside Markdown only. No reports are generated or exported.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence records.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation verification.
- [CONTRADICTION_ANALYSIS.md](CONTRADICTION_ANALYSIS.md) — uncertainty handling.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — partial reports.
