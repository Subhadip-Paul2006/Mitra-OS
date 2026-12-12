# Contradiction Analysis

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a contradiction analysis subsystem for research. Detects conflicting claims and surfaces uncertainty to the user rather than forcing a single answer when evidence is inconclusive.

## Contradiction categories

| Category | Description | Example |
|----------|-------------|---------|
| Conflicting numerical claims | Different numbers for same fact | Two sources report different prices |
| Different publication dates | Same topic, sources published at different times | 2022 vs 2026 documentation |
| Different definitions | Same term defined differently | "API rate limit" defined two ways |
| Incompatible methodologies | Sources use different methods | Survey vs controlled experiment |
| Outdated documentation | Source no longer reflects current state | Deprecated API documented as current |
| Conflicting official sources | Two official sources disagree | Vendor docs vs vendor blog |
| Duplicate syndicated reporting | Same claim repeated across sources | Not independent corroboration |
| Conflicting user-provided evidence | User evidence conflicts with source | User quote vs retrieved source |

## Contradiction resolution workflow

```mermaid
flowchart TD
    Detect[Contradiction detected] --> Compare[Compare sources]
    Compare --> Temporal[Temporal reconciliation: newer source preferred?]
    Temporal --> Definition[Definition alignment: same term?]
    Definition --> Prioritize[Evidence prioritization: primary > secondary]
    Prioritize --> Uncertain[Uncertainty remains?]
    Uncertain -- Yes --> Surface[Surface contradiction to user]
    Uncertain -- No --> Resolve[Resolve with prioritized evidence]
    Surface --> Escalate[Escalate for unresolved conflicts]
    Escalate --> UserDecision[User decides or marks unresolved]
    UserDecision --> Report[Report with uncertainty noted]
```

## Contradiction identification

- Compare claims across sources on same topic.
- Flag numerical mismatches, date mismatches, definition mismatches.
- Detect syndication: same claim appearing in multiple sources traced to one origin.

## Evidence prioritization

1. Primary sources over secondary sources.
2. Official documentation over third-party commentary.
3. Newer publication date (when topic is time-sensitive).
4. Sources with documented methodology over sources without.
5. Independent sources over syndicated copies.

## User-visible uncertainty

- Contradictions surfaced in research report with "uncertainty" section.
- Each contradiction shows: claim, conflicting sources, differing values, suggested resolution.
- User may explicitly confirm resolution or leave unresolved.
- Unresolved contradictions do not block report; reported with uncertainty noted.

## Documentation-only boundary

No contradiction analyzer, evidence prioritizer, or conflict resolution UI exists. All behavior is conceptual guidance inside Markdown only. No contradictions are detected.

## Cross-references

- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence model and claim validation.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source credibility.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — publication vs retrieval dates.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation verification.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — uncertainty in reports.
