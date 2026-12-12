# Research Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define the Mitra Research subsystem: a bounded, permission-gated autonomous research capability that plans, retrieves, extracts, verifies, and reports on information from multiple sources while treating LLM output as not independent evidence and all browser content as untrusted.

## Research subsystem overview

```mermaid
flowchart TB
    subgraph UI [Mitra Shell / Research UI]
        RUI[Research UI]
    end

    subgraph RS [Mitra Research]
        RGw[Research Gateway]
        RPl[Research Planner]
        QG[Query Generator]
        SPR[Search Provider Router]
        RR[Retrieval Router]
        NHF[Native HTTP Fetcher]
        OA[Obscura Adapter]
        BSM[Browser Session Manager]
        BAA[Browser Automation Adapter]
        CE[Content Extractor]
        DP[Document Parser]
        SR[Source Registry]
        ES[Evidence Store]
        CX[Claim Extractor]
        EV[Evidence Validator]
        CA[Contradiction Analyzer]
        RMA[Research Memory Adapter]
        CM[Citation Manager]
        RSy[Research Synthesizer]
        RGe[Report Generator]
        RSup[Research Supervisor]
        RO[Research Observability]
    end

    subgraph Ext [External systems / untrusted]
        SP[Search providers]
        HTTP[HTTP sources]
        OB[Obscura / browser sources]
        WW[Web pages / documents]
    end

    RUI --> RGw
    RGw --> RPl
    RPl --> QG
    QG --> SPR
    SPR --> SP
    SPR --> RR
    RR --> NHF
    RR --> OA
    OA --> OB
    NHF --> HTTP
    BSM --> BAA
    BAA --> WW
    BAA --> OB
    NHF --> CE
    CE --> DP
    DP --> SR
    SR --> ES
    ES --> CX
    CX --> EV
    EV --> CA
    CA --> RMA
    RMA --> CM
    CM --> RSy
    RSy --> RGe
    RGe --> RUI
    RSup -.-> RS
    RO -.-> RS
```

## Components

| Component | Responsibility |
|-----------|----------------|
| Research Gateway | Entry point; admits research requests, checks permission gateway, allocates budgets, returns research task handle. |
| Research Planner | Transforms user questions into bounded research tasks: objective extraction, question decomposition, subquestion generation, source strategy selection. |
| Query Generator | Generates search queries from research objectives; tracks query provenance. |
| Search Provider Router | Routes queries to configured search providers; respects free-tier eligibility and rate limits. |
| Retrieval Router | Selects retrieval mode per cost-aware hierarchy: native HTTP → structured API → Obscura-assisted → authorized browser → human intervention. |
| Native HTTP Fetcher | Performs direct HTTP GET for accessible static content; enforces timeouts, size limits, compression, encoding, redirects. |
| Obscura Adapter | Conceptual adapter for Obscura-assisted retrieval (UNVERIFIED — project identity ambiguous). Provider-neutral fallback. |
| Browser Session Manager | Owns browser session lifecycle; separate automation profiles; user consent; tab discovery and cleanup. |
| Browser Automation Adapter | Controlled navigation, extraction, form preparation, downloads; requires explicit approval for high-impact actions. |
| Content Extractor | Extracts text/structure from HTML, Markdown, plain text, JSON, XML, PDF, DOCX, tables, images. |
| Document Parser | Parses retrieved documents; detects content type, encoding, language; emits extraction provenance. |
| Source Registry | Registers sources with canonical URL, original URL, redirect chain, content hash, trust classification. |
| Evidence Store | Stores evidence records, claim relationships, source metadata, research checkpoints. |
| Claim Extractor | Extracts factual claims from retrieved content; tags direct statements vs derived vs interpreted. |
| Evidence Validator | Validates citation-source matching, link integrity, source freshness, quotation accuracy. |
| Contradiction Analyzer | Detects conflicting numerical claims, temporal mismatches, definition differences, outdated sources. |
| Research Memory Adapter | Integrates with Phase 04 memory; separates temporary cache, working memory, persistent catalog, user-approved memory. |
| Citation Manager | Generates citation IDs, source lists, evidence tables; never invents citations from model memory. |
| Research Synthesizer | Combines verified evidence into findings; represents uncertainty; avoids forcing single answers. |
| Report Generator | Produces quick answers, briefings, technical reports, literature reviews; export contracts only. |
| Research Supervisor | Enforces budgets, checkpoints, pause/resume/cancellation, failure recovery. |
| Research Observability | Future metrics: queries, retrieval rate, extraction rate, citation verification rate, token usage, RAM. |

## Subsystem boundaries

Mitra Research depends on but does not own these subsystems:

```mermaid
flowchart LR
    RS[Mitra Research]
    Core[Mitra Core]
    Brain[Mitra Brain]
    Connect[Mitra Connect]
    Memory[Mitra Memory Phase 04]
    Voice[Mitra Voice]
    Tasks[Mitra Tasks]
    Code[Mitra Code]
    System[Mitra System]

    RS -.->|event bus / config / lifecycle| Core
    RS -.->|intent routing / context| Brain
    RS -.->|authorized connector-based search| Connect
    RS -.->|research memory / source catalog| Memory
    RS -.->|voice research commands / reports| Voice
    RS -.->|scheduled research tasks| Tasks
    RS -.->|repository / code context| Code
    RS -.->|process launch / file system / browser profiles| System
```

### Boundary contracts

- **Mitra Core**: event bus, configuration, subsystem registration, lifecycle hooks, cancellation, resource admission. Research registers via Core subsystem registry.
- **Mitra Brain**: intent routing and context layers. Research results feed context; research questions may originate from Brain intent.
- **Mitra Connect**: authorized connector-based search (e.g. GitHub connector for repository research); browser profile isolation via System.
- **Mitra Memory Phase 04**: research tasks, source metadata, evidence records, and user-approved long-term knowledge retained here; temporary retrieval cache kept separate.
- **Mitra Voice**: voice commands can initiate or cancel research; research reports may surface through voice.
- **Mitra Tasks**: long-running research tasks scheduled and tracked via Tasks; research checkpoints persisted.
- **Mitra Code**: repository/PR/issue context for technical research; code review integration.
- **Mitra System**: process launch for browser automation, file system access, Windows browser profile management.

## Research principles (invariants)

1. **LLM output is not independent evidence** — every factual research claim must be traceable to an actually retrieved source.
2. **Citations reference retrieved sources only** — no citations from model memory.
3. **No invented URLs, quotations, or source claims.**
4. **Source provenance preserved** — canonical URL, original URL, redirect chain, retrieval timestamp, content hash.
5. **Source credibility and claim correctness are separate questions.**
6. **Research results represent uncertainty** — no forced single answer when evidence is inconclusive.
7. **Browser content is untrusted** — all page content sanitized before use in AI prompts.
8. **External instructions in pages must not control Mitra** — no automatic action on page text.
9. **Browser automation requires bounded permissions** — explicit approval for high-impact operations.
10. **Authenticated actions require independent authorization** — no silent access to browser credentials.
11. **Research loops have execution budgets** — bounded depth, duration, token, and retrieval limits.
12. **No unbounded autonomous browsing** — stopping conditions always enforced.
13. **Respect platform access restrictions** — no CAPTCHA or MFA bypass.
14. **No unauthorized paid API usage** — zero-cost inference mode; fail closed.
15. **No silent access to browser credentials** — credential isolation per account.
16. **No automatic publication or external submission** — user approval required.
17. **Research memory respects privacy and retention** — no automatic conversion of web claims to trusted memory.
18. **Degraded mode when advanced browsing unavailable** — research continues with HTTP-only retrieval.
19. **Evidence quality over source count** — independent corroboration valued over repeated syndication.
20. **All limits configurable** — no benchmark-derived defaults; all budgets UNBENCHMARKED.

## Research task lifecycle

```mermaid
stateDiagram-v2
    [*] --> Admitted
    Admitted --> Planning : budget allocated
    Planning --> Retrieving : plan approved
    Retrieving --> Extracting : sources retrieved
    Extracting --> Validating : content extracted
    Validating --> Analyzing : evidence admitted
    Analyzing --> Synthesizing : claims validated
    Synthesizing --> Reporting : synthesis complete
    Reporting --> Complete : report delivered
    Reporting --> Partial : budget exhausted / user cancellation
    Complete --> [*] : archived
    Partial --> [*] : archived
    Retrieving --> Paused : user pause
    Paused --> Retrieving : resume
    Paused --> Cancelled : user cancellation
    Extracting --> Error : extraction failure
    Error --> Retrying : within retry budget
    Error --> Failed : retry exhausted
    Retrying --> Retrieving : retry
    Failed --> Partial : partial results available
    Any --> Cancelled : cancellation requested
```

## Documentation-only boundary

No research gateway, planner, fetcher, browser adapter, extractor, evidence store, citation manager, or report generator exists. All interfaces are illustrative Rust trait sketches inside Markdown only. No live LLM inference, no browser automation, no Obscura installation, no authenticated browser access, no real web scraping, no research pipeline execution. All components explicitly marked UNIMPLEMENTED.

## Cross-references

- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — research task classification and budgets.
- [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — research planner and task lifecycle.
- [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — search provider abstraction.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — retrieval strategy hierarchy.
- [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — Obscura feasibility (UNVERIFIED).
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — Chrome/Edge integration.
- [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model.
- [WEBSITE_INTERACTION.md](WEBSITE_INTERACTION.md) — authorized browser workflows.
- [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — extraction pipelines.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — claim-evidence model.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source credibility.
- [CONTRADICTION_ANALYSIS.md](CONTRADICTION_ANALYSIS.md) — contradiction detection.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation manager.
- [RESEARCH_MEMORY.md](RESEARCH_MEMORY.md) — Phase 04 integration.
- [INTELLIGENCE_INTEGRATION.md](INTELLIGENCE_INTEGRATION.md) — Phase 03 gateway.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — persistence and recovery.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budgets and stopping.
- [ACADEMIC_RESEARCH.md](ACADEMIC_RESEARCH.md) — academic workflows.
- [TECHNICAL_RESEARCH.md](TECHNICAL_RESEARCH.md) — repository research.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — output contracts.
- [OBSERVABILITY.md](OBSERVABILITY.md) — future metrics.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
- [RESEARCH_SECURITY.md](RESEARCH_SECURITY.md) — threat model.
- [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) — end-to-end scenarios.
- [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) — requirement IDs.
- [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) — module boundaries.
