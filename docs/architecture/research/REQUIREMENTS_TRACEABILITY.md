# Requirements Traceability

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Trace each Phase 07 research requirement (MITRA-*) to the research document that defines it and the execution scenario that exercises it. All requirements are UNVERIFIED until implemented and tested.

## Requirement identifiers

| ID | Area | Definition document | Exercising scenario | Status |
|----|------|---------------------|---------------------|--------|
| MITRA-RES-001 | Research Gateway | RESEARCH_ARCHITECTURE.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-RES-002 | Research Planner | RESEARCH_ARCHITECTURE.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-RES-003 | Query Generator | RESEARCH_ARCHITECTURE.md | Scenario 3 | UNIMPLEMENTED |
| MITRA-RES-004 | Research Supervisor | RESEARCH_ARCHITECTURE.md | Scenario 3 | UNIMPLEMENTED |
| MITRA-RES-005 | Research Observability | RESEARCH_ARCHITECTURE.md | Scenario 22 | UNIMPLEMENTED |
| MITRA-SEARCH-001 | Search Provider Router | SEARCH_PROVIDERS.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-SEARCH-002 | Search Request contract | SEARCH_PROVIDERS.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-SEARCH-003 | Search Result contract | SEARCH_PROVIDERS.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-SEARCH-004 | Source Candidate contract | SEARCH_PROVIDERS.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-SEARCH-005 | Search Budget contract | SEARCH_PROVIDERS.md | Scenario 22 | UNIMPLEMENTED |
| MITRA-SEARCH-006 | Search Error contract | SEARCH_PROVIDERS.md | Scenario 14 | UNIMPLEMENTED |
| MITRA-HTTP-001 | Native HTTP Fetcher | RETRIEVAL_ROUTING.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-HTTP-002 | Retrieval eligibility | RETRIEVAL_ROUTING.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-HTTP-003 | Retrieval fallback | RETRIEVAL_ROUTING.md | Scenario 13 | UNIMPLEMENTED |
| MITRA-HTTP-004 | HTTP-first retrieval | RETRIEVAL_ROUTING.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-OBSCURA-001 | Obscura Adapter | OBSCURA_INTEGRATION.md | Scenario 8 | UNIMPLEMENTED |
| MITRA-OBSCURA-002 | Obscura project identity | OBSCURA_INTEGRATION.md | Scenario 8 | UNVERIFIED |
| MITRA-OBSCURA-003 | Provider-neutral browser fallback | OBSCURA_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-001 | Browser Session Manager | BROWSER_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-002 | Browser Automation Adapter | BROWSER_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-003 | Browser session lifecycle | BROWSER_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-004 | Browser session authorization | BROWSER_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-005 | Browser session isolation | BROWSER_INTEGRATION.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-BROWSER-006 | Read-only vs form-filling actions | BROWSER_INTEGRATION.md | Scenario 16 | UNIMPLEMENTED |
| MITRA-BROWSER-007 | Download handling | WEBSITE_INTERACTION.md | Scenario 15 | UNIMPLEMENTED |
| MITRA-BROWSER-008 | Account-changing actions | WEBSITE_INTERACTION.md | Scenario 16 | UNIMPLEMENTED |
| MITRA-BROWSER-009 | Financial actions | WEBSITE_INTERACTION.md | Scenario 16 | UNIMPLEMENTED |
| MITRA-EXTRACT-001 | Content Extractor | CONTENT_EXTRACTION.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-EXTRACT-002 | Document Parser | CONTENT_EXTRACTION.md | Scenario 10 | UNIMPLEMENTED |
| MITRA-EXTRACT-003 | Extraction pipeline | CONTENT_EXTRACTION.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-EXTRACT-004 | OCR conditional fallback | CONTENT_EXTRACTION.md | Scenario 10 | UNIMPLEMENTED |
| MITRA-EXTRACT-005 | Provenance fields | CONTENT_EXTRACTION.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-SOURCE-001 | Source Registry | SOURCE_PROVENANCE.md | Scenario 7 | UNIMPLEMENTED |
| MITRA-SOURCE-002 | Source lifecycle | SOURCE_PROVENANCE.md | Scenario 12 | UNIMPLEMENTED |
| MITRA-SOURCE-003 | Deduplication/canonicalization | SOURCE_PROVENANCE.md | Scenario 12 | UNIMPLEMENTED |
| MITRA-SOURCE-004 | Access restrictions recording | SOURCE_PROVENANCE.md | Scenario 21 | UNIMPLEMENTED |
| MITRA-EVIDENCE-001 | Evidence Store | EVIDENCE_MODEL.md | Scenario 20 | UNIMPLEMENTED |
| MITRA-EVIDENCE-002 | Claim field table | EVIDENCE_MODEL.md | Scenario 11 | UNIMPLEMENTED |
| MITRA-EVIDENCE-003 | Evidence Item field table | EVIDENCE_MODEL.md | Scenario 11 | UNIMPLEMENTED |
| MITRA-EVIDENCE-004 | Relationship types | EVIDENCE_MODEL.md | Scenario 11 | UNIMPLEMENTED |
| MITRA-EVIDENCE-005 | Claim validation state machine | EVIDENCE_MODEL.md | Scenario 11 | UNIMPLEMENTED |
| MITRA-CITE-001 | Citation Manager | CITATION_VERIFICATION.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-CITE-002 | Citation fields | CITATION_VERIFICATION.md | Scenario 1 | UNIMPLEMENTED |
| MITRA-CITE-003 | Output formats | CITATION_VERIFICATION.md | Scenario 20 | UNIMPLEMENTED |
| MITRA-CITE-004 | Verification workflow | CITATION_VERIFICATION.md | Scenario 23 | UNIMPLEMENTED |
| MITRA-CITE-005 | Seven verification checks | CITATION_VERIFICATION.md | Scenario 23 | UNIMPLEMENTED |
| MITRA-RESEARCHMEM-001 | Research Memory Adapter | RESEARCH_MEMORY.md | Scenario 21 | UNIMPLEMENTED |
| MITRA-RESEARCHMEM-002 | Temporary cache | RESEARCH_MEMORY.md | Scenario 24 | UNIMPLEMENTED |
| MITRA-RESEARCHMEM-003 | Working memory | RESEARCH_MEMORY.md | Scenario 24 | UNIMPLEMENTED |
| MITRA-RESEARCHMEM-004 | Source catalog | RESEARCH_MEMORY.md | Scenario 24 | UNIMPLEMENTED |
| MITRA-RESEARCHMEM-005 | Semantic memory | RESEARCH_MEMORY.md | Scenario 24 | UNIMPLEMENTED |
| MITRA-RESSEC-001 | Threat control matrix | RESEARCH_SECURITY.md | Scenario 16 | UNIMPLEMENTED |
| MITRA-RESSEC-002 | SSRF protection | RESEARCH_SECURITY.md | Scenario 17 | UNIMPLEMENTED |
| MITRA-RESSEC-003 | Prompt injection control | RESEARCH_SECURITY.md | Scenario 16 | UNIMPLEMENTED |
| MITRA-RESSEC-004 | Deterministic security controls | RESEARCH_SECURITY.md | Scenario 17 | UNIMPLEMENTED |
| MITRA-RESPERF-001 | Resource profiles | RESOURCE_MANAGEMENT.md | Scenario 9 | UNIMPLEMENTED |
| MITRA-RESPERF-002 | Budget enforcement | RESEARCH_BUDGETS.md | Scenario 22 | UNIMPLEMENTED |
| MITRA-RESPERF-003 | Stopping conditions | RESEARCH_BUDGETS.md | Scenario 22 | UNIMPLEMENTED |

## Requirement status summary

| Status | Count |
|--------|-------|
| UNIMPLEMENTED | 57 |
| UNVERIFIED | 1 |

No requirement is implemented. All Phase 07 research requirements are proposed design only.

## Documentation-only boundary

No requirements tracker, validation harness, or test suite exists. All requirement-to-document mappings are conceptual guidance inside Markdown only. No requirements are tracked or validated.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem and components.
- [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) — 24 research scenarios.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — research budgets and stopping conditions.
- [RESEARCH_SECURITY.md](RESEARCH_SECURITY.md) — research threat model.
