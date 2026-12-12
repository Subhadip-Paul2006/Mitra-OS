# Phase 07 Handover — Research Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Summary

Phase 07 defines the complete Mitra Research subsystem as proposed architecture documentation. All 29 research documents, 15 ADRs, 12 Archify visual artifacts, Mermaid diagrams, index updates, roadmap, and this handover are complete. No implementation exists — all components are UNIMPLEMENTED.

## What was completed

### Research documents (29)

All under `docs/architecture/research/`:

| # | Document | Key content |
|---|----------|-------------|
| 1 | INDEX.md | Directory index, boundaries, documentation-only disclaimer |
| 2 | RESEARCH_ARCHITECTURE.md | 22 components, Mermaid flowcharts, 20 invariants |
| 3 | RESEARCH_PROFILES.md | 7 profiles, budgets, stopping criteria |
| 4 | RESEARCH_PLANNING.md | Planner, lifecycle state diagram, subquestion graph |
| 5 | SEARCH_PROVIDERS.md | Provider contracts, source evaluation checklist |
| 6 | RETRIEVAL_ROUTING.md | 5-mode hierarchy, fallback flowcharts |
| 7 | OBSCURA_INTEGRATION.md | UNVERIFIED, provider-neutral browser adapter |
| 8 | BROWSER_INTEGRATION.md | Session lifecycle, authorization, action types |
| 9 | BROWSER_SECURITY.md | 18-threat matrix, DNS rebinding, trust boundaries |
| 10 | WEBSITE_INTERACTION.md | 11 authorized workflows, action contracts |
| 11 | CONTENT_EXTRACTION.md | 12 formats, extraction pipeline, OCR fallback |
| 12 | SOURCE_PROVENANCE.md | 17-field registry, lifecycle, dedup |
| 13 | EVIDENCE_MODEL.md | Claim → Evidence → Source, validation state machine |
| 14 | SOURCE_QUALITY.md | 10-factor assessment, credibility principles |
| 15 | CONTRADICTION_ANALYSIS.md | 8 categories, resolution workflow |
| 16 | CITATION_VERIFICATION.md | 7 checks, verification workflow |
| 17 | RESEARCH_MEMORY.md | 4 storage boundaries, retention, privacy |
| 18 | INTELLIGENCE_INTEGRATION.md | 8 model roles, gateway/quota usage |
| 19 | LONG_RUNNING_RESEARCH.md | Checkpoints, pause/resume/cancellation |
| 20 | RESEARCH_BUDGETS.md | 10 budgets, 7 stopping conditions |
| 21 | ACADEMIC_RESEARCH.md | 8 workflows, paywalled = abstract only |
| 22 | TECHNICAL_RESEARCH.md | 6 source types, README-only = unverified |
| 23 | REPORT_GENERATION.md | 8 types, 11 fields, 4 formats |
| 24 | OBSERVABILITY.md | 16 metrics, estimated vs measured |
| 25 | RESOURCE_MANAGEMENT.md | 3 profiles, browser process policy |
| 26 | RESEARCH_SECURITY.md | 16-threat matrix, 12 controls |
| 27 | EXECUTION_SCENARIOS.md | 24 scenarios with Mermaid sequence diagrams |
| 28 | REQUIREMENTS_TRACEABILITY.md | MITRA-RES* IDs mapped to docs and scenarios |
| 29 | IMPLEMENTATION_CONTRACT.md | Module boundaries, illustrative Rust traits |

### Architecture decision records (15)

ADR-0080 through ADR-0094, all PROPOSED:

- ADR-0080: Research subsystem architecture
- ADR-0081: HTTP-first retrieval hierarchy
- ADR-0082: Search provider abstraction
- ADR-0083: Obscura integration (UNVERIFIED)
- ADR-0084: Browser session isolation
- ADR-0085: Browser security controls
- ADR-0086: Evidence provenance model
- ADR-0087: Claim validation state machine
- ADR-0088: Citation verification
- ADR-0089: Research memory boundaries
- ADR-0090: Research budgets and stopping conditions
- ADR-0091: Long-running research and recovery
- ADR-0092: Report generation and export
- ADR-0093: Resource-aware browsing profiles
- ADR-0094: Documentation-only execution boundary

### Archify visual artifacts (12)

All under `docs/architecture/visuals/phase-07/`, each passing all 4 gates:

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
- `docs/roadmap/PHASE_07.md` — Phase 07 roadmap
- `docs/architecture/visuals/phase-07/INDEX.md` — visual artifact index

## What remains

### Unverified / open items

1. **Obscura project identity unresolved** — 5+ distinct projects share the name; integration marked UNVERIFIED. Provider-neutral browser adapter is the primary dynamic-page mechanism. Future verification required.

2. **No search provider selected** — all provider integrations are UNVERIFIED. No assumption that unrestricted free search APIs exist.

3. **All resource budgets UNBENCHMARKED** — Ultra Lite (4 GB), Balanced (8 GB), Performance (16 GB+) profiles defined but not measured against target hardware (Windows 10/11 x64, 4 GB RAM, no dedicated GPU).

4. **Graphify refresh pending** — `scripts/graphify-refresh.ps1` should be run to incorporate Phase 07 changes into the knowledge graph.

5. **No implementation** — no Rust source, Cargo changes, crates, or runtime dependencies. Phase 07 cannot proceed to implementation without owner authorization.

### Dependencies for next phase

- Phase 06 connector architecture (complete, documentation only)
- Phase 03 intelligence architecture (gateway, quota management)
- Phase 04 memory architecture (source catalog, semantic memory)

### Phase 08 (deferred)

Proactive automation is deferred pending owner authorization. Research subsystem feeds into Phase 08 but remains documentation-only.

## Constraints that apply

- Zero cost: no paid inference, no quota evasion
- No CAPTCHA or MFA bypass
- No silent access to browser credentials
- No automatic publication or external submission
- Browser automation requires explicit user consent
- No commit or push without owner direction
- All upcoming phases documentation-only until owner authorization

## Cross-references

- [Phase 07 Research Index](../architecture/research/INDEX.md)
- [Phase 07 ADRs](../decisions/INDEX.md) — ADR-0080 through ADR-0094
- [Phase 07 Visual Index](../architecture/visuals/phase-07/INDEX.md)
- [Phase 07 Roadmap](../roadmap/PHASE_07.md)
- [Phase 06 Handover](PHASE_06_HANDOVER.md) — connector architecture baseline
- [Engineering constitution](../../AGENTS.md) — invariants and boundaries
