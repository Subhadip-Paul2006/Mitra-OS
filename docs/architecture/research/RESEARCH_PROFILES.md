# Research Profiles

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define seven research task profiles. Each profile specifies required evidence, source selection strategy, and all configurable limits. All limits are configurable; no benchmark-derived defaults are invented. All resource budgets remain UNBENCHMARKED.

## Research profile table

| Profile | Required evidence | Source selection strategy | Time budget | Token budget | Retrieval budget | Max depth | Browser requirements | Validation requirements | Expected output | Stopping criteria |
|---------|-------------------|---------------------------|-------------|--------------|------------------|-----------|----------------------|-------------------------|-----------------|-------------------|
| Quick lookup | One authoritative source | Official docs / direct URL | Configurable | Configurable | 1–3 pages | 1 | Optional (read-only) | Citation existence | Quick factual answer | Evidence sufficient |
| Standard research | 3–5 sources, cross-checked | Search providers + official docs | Configurable | Configurable | 5–10 pages | 2 | Optional | Citation + link integrity | Comparison table | Budget or sufficient |
| Deep research | 8+ sources, iterative | Multi-provider search + retrieval | Configurable | Configurable | 10–25 pages | 3 | Conditional (dynamic content) | Citation + contradiction check | Research briefing | Unresolved contradictions surfaced |
| Technical research | Official docs, repos, changelogs, issues | GitHub + official documentation | Configurable | Configurable | 5–15 pages | 2 | Conditional | Source-type distinction | Technical report | Source exhaustion |
| Academic research | Papers, abstracts, methodologies, citations | Academic metadata services | Configurable | Configurable | 5–20 pages | 2 | Optional | Publisher access respected | Literature review | Full-text unavailable |
| Market research | Products, competitors, pricing, trends | Public catalogs + news search | Configurable | Configurable | 5–15 pages | 2 | Optional | Date freshness check | Market report | Budget exhausted |
| Investigative comparison | Conflicting claims, source histories | Multi-source, syndication-aware | Configurable | Configurable | 10–30 pages | 3 | Conditional | Contradiction analysis | Evidence matrix | Contradictions resolved or surfaced |
| Repository research | README, source, tests, releases, advisories | GitHub + package registries | Configurable | Configurable | 5–15 pages | 2 | Conditional | Feature existence verification | Source-backed analysis | Repository exhausted |

## Per-profile constraints

### Quick lookup
- Single factual question requiring limited evidence.
- Source: one authoritative source (official documentation or direct URL).
- Browser: optional, read-only only.
- Stopping: evidence sufficient or source unavailable.

### Standard research
- Multi-source comparison and synthesis.
- Source strategy: search providers plus official documentation.
- Validation: citation existence and link integrity where checkable.

### Deep research
- Iterative investigation across many sources.
- Max depth 3; conditional browser for dynamic content.
- Validation: citation plus contradiction check.
- Stopping: unresolved contradictions surfaced to user.

### Technical research
- Official documentation, repositories, changelogs, implementation references.
- Distinguishes repository documentation from actual source code, tests, maintainer statements, user reports, released artifacts.
- Does not claim a feature exists solely because a README mentions it.

### Academic research
- Papers, abstracts, methodologies, research findings.
- Evaluates official academic metadata services where appropriate.
- Respects publisher access restrictions; does not assume all papers freely downloadable.

### Market research
- Products, competitors, pricing, trends, industry evidence.
- Public catalogs plus news search.
- Freshness validation required.

### Investigative comparison
- Conflicting claims, source histories, uncertainty.
- Syndication-aware: several articles repeating one original report are not independent corroboration.
- Contradictions surfaced to user, not forced to single answer.

### Repository research
- Source-backed analysis of software projects.
- Integrates conceptually with the future autonomous coding subsystem (Phase 08+).
- Does not implement coding agents in Phase 07.

## Budget configurability

All limits (time, token, retrieval, depth, concurrent tasks, retries, storage) are user-configurable per research task. No defaults are asserted as validated. When a provider fails or a source becomes unavailable, the research task continues with remaining sources or produces a partial report.

## Documentation-only boundary

No research profile engine, budget enforcer, or profile selector exists. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — research planner.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budgets and stopping policies.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
- [TECHNICAL_RESEARCH.md](TECHNICAL_RESEARCH.md) — repository research.
- [ACADEMIC_RESEARCH.md](ACADEMIC_RESEARCH.md) — academic workflows.
