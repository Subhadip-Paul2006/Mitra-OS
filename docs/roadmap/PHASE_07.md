# Phase 07 Roadmap — Research Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Overview

Phase 07 defines the Mitra Research subsystem: autonomous research planning, multi-source information discovery, search provider integration, HTTP retrieval, Obscura-assisted browser research (UNVERIFIED), authorized Chrome/Edge interaction, webpage/PDF/document extraction, source credibility evaluation, evidence verification, contradiction detection, citation generation, research memory and source catalogs, long-running research tasks, research progress reporting, bounded iterative research, structured research reports, research result export, and secure browser-based actions.

All Phase 07 artifacts are documentation only. No implementation is authorized without owner direction.

## Scope

The research subsystem includes 22 components across these boundaries:

- **Mitra Core ↔ Brain**: Research Gateway, Research Supervisor
- **Brain internal**: Research Planner, Query Generator, Content Extractor, Document Parser, Claim Extractor, Evidence Validator, Contradiction Analyzer, Research Synthesizer
- **Connect boundary**: Search Provider Router, Retrieval Router, Native HTTP Fetcher, Obscura Adapter (UNVERIFIED)
- **Voice/System boundary**: Browser Session Manager, Browser Automation Adapter
- **Memory boundary**: Source Registry, Evidence Store, Research Memory Adapter
- **Core output**: Report Generator
- **Core observability**: Research Observability

## Research profiles

Seven profiles with distinct budgets and stopping criteria:

| Profile | Use case | Budget emphasis |
|---------|----------|-----------------|
| Quick lookup | Simple factual questions | Minimal queries, fast |
| Standard | General research | Moderate queries |
| Deep | Comprehensive research | Iterative, max depth 3 |
| Technical | API/docs research | Source verification focus |
| Academic | Literature review | Open-access focus |
| Market | Market research | Source credibility |
| Investigative | Contradiction-heavy research | Evidence quality |

## Retrieval hierarchy (5 modes)

1. **Native HTTP Fetcher** — HTTP-first, preferred mode
2. **Structured API** — provider API access
3. **Obscura** — UNVERIFIED, ambiguous project identity
4. **Authorized Browser** — explicit consent, isolated profile
5. **Human Intervention** — user-assisted retrieval

## Key constraints

- Zero cost: no paid inference, no quota evasion
- No CAPTCHA or MFA bypass
- No silent access to browser credentials
- No automatic publication or external submission
- Browser automation requires explicit user consent
- Citations only from retrieved sources, never model memory
- All resource budgets UNBENCHMARKED
- Obscura integration UNVERIFIED

## Deliverables

### Research documents (29)

All under `docs/architecture/research/`:

1. INDEX.md
2. RESEARCH_ARCHITECTURE.md
3. RESEARCH_PROFILES.md
4. RESEARCH_PLANNING.md
5. SEARCH_PROVIDERS.md
6. RETRIEVAL_ROUTING.md
7. OBSCURA_INTEGRATION.md
8. BROWSER_INTEGRATION.md
9. BROWSER_SECURITY.md
10. WEBSITE_INTERACTION.md
11. CONTENT_EXTRACTION.md
12. SOURCE_PROVENANCE.md
13. EVIDENCE_MODEL.md
14. SOURCE_QUALITY.md
15. CONTRADICTION_ANALYSIS.md
16. CITATION_VERIFICATION.md
17. RESEARCH_MEMORY.md
18. INTELLIGENCE_INTEGRATION.md
19. LONG_RUNNING_RESEARCH.md
20. RESEARCH_BUDGETS.md
21. ACADEMIC_RESEARCH.md
22. TECHNICAL_RESEARCH.md
23. REPORT_GENERATION.md
24. OBSERVABILITY.md
25. RESOURCE_MANAGEMENT.md
26. RESEARCH_SECURITY.md
27. EXECUTION_SCENARIOS.md
28. REQUIREMENTS_TRACEABILITY.md
29. IMPLEMENTATION_CONTRACT.md

### Architecture decision records (15)

All under `docs/decisions/`:

ADR-0080 through ADR-0094 covering:
- Research subsystem architecture
- HTTP-first retrieval hierarchy
- Search provider abstraction
- Obscura integration (UNVERIFIED)
- Browser session isolation
- Browser security controls
- Evidence provenance model
- Claim validation state machine
- Citation verification
- Research memory boundaries
- Research budgets and stopping conditions
- Long-running research and recovery
- Report generation and export
- Resource-aware browsing profiles
- Documentation-only execution boundary

### Archify visual artifacts (12)

All under `docs/architecture/visuals/phase-07/`:
Each with `.architecture.json` or `.explainer.json` spec, generated `.html`, and receipts (validate, deliver, check, browser-check):

1. research-architecture
2. research-planning
3. retrieval-hierarchy
4. browser-session
5. browser-security
6. content-extraction
7. evidence-provenance
8. citation-verification
9. long-running-research
10. resource-management
11. execution-scenarios
12. obscura-browser-adapter

### Index and roadmap updates

- `docs/INDEX.md` — Phase 07 paragraph added
- `docs/decisions/INDEX.md` — ADR-0080 through ADR-0094 rows added
- `docs/roadmap/CURRENT_PHASE.md` — Phase 07 completion paragraph added
- `docs/roadmap/PHASE_07.md` — this file
- `docs/handovers/PHASE_07_HANDOVER.md` — Phase 07 handover

## Acceptance criteria

- All 29 research documents exist with documentation-only disclaimers
- All 15 ADRs created with PROPOSED status
- All 12 Archify artifacts pass all 4 gates (validate, deliver, check, browser-check)
- All Mermaid diagrams validated with 0 syntax failures
- Indexes updated for Phase 07
- Graphify refresh run for Phase 07
- PHASE_07_HANDOVER.md created
- No Rust source, Cargo changes, crates, or runtime dependencies added
- No commit or push without owner direction

## Dependencies

- Phase 06 connector architecture (complete, documentation only)
- Phase 03 intelligence architecture (gateway, quota management)
- Phase 04 memory architecture (source catalog, semantic memory)

## Open decisions

- Obscura project identity unresolved; marked UNVERIFIED pending future verification
- No specific search provider selected; all provider integrations UNVERIFIED
- All resource budgets UNBENCHMARKED pending target-device validation

## Next phase

Phase 08 (proactive automation) is deferred pending owner authorization for implementation. Research subsystem remains documentation-only.
