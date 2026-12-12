# Phase 07 Research Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

This directory documents the proposed Mitra Research subsystem: autonomous research planning, multi-source information discovery, search provider integration, HTTP retrieval, Obscura-assisted browser research (UNVERIFIED), authorized Chrome/Edge interaction, webpage/PDF/document extraction, source credibility evaluation, evidence verification, contradiction detection, citation generation, research memory and source catalogs, long-running research tasks, research progress reporting, bounded iterative research, structured research reports, research result export, and secure browser-based actions. All components remain unimplemented.

## Documents

1. [INDEX.md](INDEX.md) — directory index and navigation
2. [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem, 22 components, subsystem boundaries
3. [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — seven research task profiles with budgets and stopping criteria
4. [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — research planner, objective extraction, subquestion generation, task lifecycle
5. [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — search provider abstraction, source evaluation, contracts
6. [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — cost-aware retrieval strategy hierarchy, fallback diagrams
7. [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — Obscura feasibility (UNVERIFIED), provider-neutral browser adapter
8. [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — Chrome/Edge integration, session isolation, user consent
9. [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model, isolation, prompt injection, SSRF protections
10. [WEBSITE_INTERACTION.md](WEBSITE_INTERACTION.md) — authorized browser workflows, action contracts
11. [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — HTML/Markdown/PDF/DOCX extraction pipelines, provenance
12. [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry, deduplication, canonicalization
13. [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — claim-evidence model, evidence admission, validation state machine
14. [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source credibility and quality assessment framework
15. [CONTRADICTION_ANALYSIS.md](CONTRADICTION_ANALYSIS.md) — contradiction detection and resolution workflows
16. [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation manager, verification workflow, link integrity
17. [RESEARCH_MEMORY.md](RESEARCH_MEMORY.md) — Phase 04 integration, storage boundaries, retention
18. [INTELLIGENCE_INTEGRATION.md](INTELLIGENCE_INTEGRATION.md) — Phase 03 gateway integration, model roles
19. [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — task persistence, checkpoints, pause/resume/cancellation
20. [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — bounded budgets, stopping conditions, partial reports
21. [ACADEMIC_RESEARCH.md](ACADEMIC_RESEARCH.md) — paper discovery, methodology extraction, citation tracking
22. [TECHNICAL_RESEARCH.md](TECHNICAL_RESEARCH.md) — repository research, docs, changelogs, security advisories
23. [REPORT_GENERATION.md](REPORT_GENERATION.md) — output contracts, export formats
24. [OBSERVABILITY.md](OBSERVABILITY.md) — future metrics, estimated vs measured
25. [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — Ultra Lite/Balanced/Performance profiles
26. [RESEARCH_SECURITY.md](RESEARCH_SECURITY.md) — threat-to-control matrix, security controls
27. [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) — 24 end-to-end research scenarios
28. [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) — MITRA-RES* requirement IDs mapped to docs
29. [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) — module boundaries, illustrative Rust interfaces

## Companion documents

- [ADRs](../../../decisions/) — Phase 07 ADRs (ADR-0080 onward, PROPOSED).
- [Visual index](../visuals/phase-07/INDEX.md) — Mermaid diagrams and Archify artifacts.
- [Phase 06 handover](../../handovers/PHASE_06_HANDOVER.md) — connector architecture baseline that research builds on.
- [Phase 03 intelligence architecture](../../intelligence/INDEX.md) — model gateway and quota management research builds on.
- [Phase 04 memory architecture](../../memory/INDEX.md) — research memory and source catalogs build on.

## Boundaries

Every component described here is a proposed contract, not implemented code. The research subsystem must:

- Treat LLM output as not independent evidence; every factual claim traceable to a retrieved source.
- Never invent URLs, quotations, or source claims.
- Treat all browser content as untrusted; external instructions embedded in pages must not control Mitra.
- Require bounded permissions for browser automation; explicit approval for high-impact operations.
- Enforce execution budgets on research loops; no unbounded autonomous browsing.
- Respect platform access restrictions; no CAPTCHA or MFA bypass; no unauthorized paid API usage.
- Never silently access browser credentials.
- Never automatically publish or submit externally.
- Respect privacy and retention policies for research memory.
- Work in degraded mode when advanced browsing is unavailable.
- Prioritize evidence quality over number of sources collected.

Local-first, zero-cost, 4 GB constraints from the [engineering constitution](../../../AGENTS.md) apply throughout.

## Documentation-only boundary

No research gateway, planner, fetcher, browser adapter, extractor, evidence store, citation manager, or report generator exists. All interfaces are illustrative Rust trait sketches inside Markdown only. No live LLM inference, no browser automation, no Obscura installation, no authenticated browser access, no real web scraping, no research pipeline execution. All components explicitly marked UNIMPLEMENTED. All resource budgets UNBENCHMARKED. All provider/API claims UNVERIFIED.
