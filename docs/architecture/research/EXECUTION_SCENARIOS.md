# Execution Scenarios

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document 24 end-to-end research scenarios. Each scenario has a Mermaid sequence diagram. All scenarios unimplemented; all provider/API claims UNVERIFIED.

## Scenario 1: Simple factual research

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant SP[Search Provider]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant EV[Evidence Validator]
    participant CM[Citation Manager]
    participant RGe[Report Generator]

    User->>RGw: research question (quick lookup)
    RGw->>RPl: plan research task
    RPl->>SPR: generate search query
    SPR->>SP: search query
    SP-->>SPR: search result
    SPR->>NHF: fetch result page
    NHF-->>CE: raw content
    CE->>EV: validate extraction
    EV->>CM: create citation
    CM->>RGe: source + citation
    RGe->>User: factual answer with citation
```

## Scenario 2: Multi-source technical research

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant CX[Claim Extractor]
    participant EV[Evidence Validator]
    participant SR[Source Registry]

    User->>RGw: technical research (API compatibility)
    RGw->>RPl: decompose into subquestions
    RPl->>SPR: search official docs
    SPR->>NHF: fetch documentation pages
    NHF-->>CE: extract content
    CE->>CX: extract technical claims
    CX->>EV: validate claims
    EV->>SR: register sources
    SR-->>RGw: verified evidence
    RGw->>User: technical report
```

## Scenario 3: Deep research with iterative searches

```mermaid
sequenceDiagram
    participant User as User
    participant RSup[Research Supervisor]
    participant RPl[Research Planner]
    participant QG[Query Generator]
    participant SPR[Search Provider Router]
    participant SP[Search Provider]
    participant NHF[Native HTTP Fetcher]
    participant CA[Contradiction Analyzer]

    User->>RSup: deep research request
    RSup->>RPl: plan with max depth 3
    RPl->>QG: generate queries (iteration 1)
    QG->>SPR: search
    SPR->>SP: query
    SP-->>SPR: results
    SPR->>NHF: fetch pages
    NHF-->>CA: content for contradiction check
    CA->>RSup: contradictions detected
    RSup->>RPl: refinement queries (iteration 2)
    RPl->>QG: generate refinement queries
    QG->>SPR: search
    SPR-->>RSup: additional results
    RSup->>User: deep research report with uncertainty
```

## Scenario 4: Academic literature comparison

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant AS[Academic Search Service]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant CM[Citation Manager]
    participant RGe[Report Generator]

    User->>RGw: academic literature review
    RGw->>RPl: plan academic research
    RPl->>SPR: search academic metadata
    SPR->>AS: query papers
    AS-->>SPR: paper metadata
    SPR->>NHF: fetch open-access full text
    NHF-->>CE: extract methodology
    CE->>CM: generate citations
    CM->>RGe: source catalog
    RGe->>User: literature review report
```

## Scenario 5: Research across official API documentation

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant EV[Evidence Validator]

    User->>RGw: research API compatibility
    RGw->>RPl: plan official docs research
    RPl->>SPR: search vendor documentation
    SPR->>NHF: fetch API reference
    NHF-->>CE: extract API specs
    CE->>EV: validate against source
    EV->>RGw: verified API facts
    RGw->>User: API compatibility report
```

## Scenario 6: Research using a GitHub repository

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant GH[GitHub API]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant SR[Source Registry]

    User->>RGw: research repository (feature existence)
    RGw->>RPl: plan repository research
    RPl->>SPR: search GitHub repository
    SPR->>GH: repository search
    GH-->>SPR: repo metadata
    SPR->>NHF: fetch README + source
    NHF-->>CE: extract feature claims
    CE->>SR: register sources with content hash
    SR->>RGw: source-backed findings
    RGw->>User: repository research report
```

## Scenario 7: HTTP retrieval of a static page

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RR[Retrieval Router]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant SR[Source Registry]

    User->>RGw: retrieve static page
    RGw->>RR: route retrieval
    RR->>NHF: HTTP GET (mode 1)
    NHF-->>CE: page content
    CE->>SR: register source + content hash
    SR->>RGw: extracted content
    RGw->>User: page content with provenance
```

## Scenario 8: Obscura-assisted retrieval (UNVERIFIED)

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RR[Retrieval Router]
    participant OA[Obscura Adapter UNVERIFIED]
    participant CE[Content Extractor]

    User->>RGw: retrieve dynamic page
    RGw->>RR: route retrieval
    RR->>OA: Obscura-assisted retrieval (UNVERIFIED)
    OA-->>CE: page content
    CE->>RGw: extracted content
    RGw->>User: content with UNVERIFIED source note
    note over RGw,OA: Obscura project identity ambiguous, integration UNVERIFIED
```

## Scenario 9: Chrome or Edge dynamic-page retrieval

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant BSM[Browser Session Manager]
    participant BAA[Browser Automation Adapter]
    participant Browser[Chrome / Edge isolated profile]
    participant CE[Content Extractor]

    User->>RGw: retrieve dynamic page (browser)
    RGw->>BSM: request browser session
    BSM->>User: explicit consent
    User->>BSM: approve
    BSM->>Browser: launch isolated profile
    Browser-->>BSM: session ready
    BSM->>BAA: navigate to URL
    BAA->>Browser: load dynamic page
    Browser-->>BAA: page loaded
    BAA->>CE: extract content
    CE->>RGw: extracted content
    RGw->>User: dynamic page content
    User->>BSM: close session
    BSM->>Browser: terminate session
```

## Scenario 10: PDF extraction with page citations

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant NHF[Native HTTP Fetcher]
    participant CE[Content Extractor]
    participant DP[Document Parser]
    participant CM[Citation Manager]

    User->>RGw: extract PDF with citations
    RGw->>NHF: fetch PDF
    NHF-->>DP: PDF content
    DP->>CE: extract text + page numbers
    CE->>CM: create citation with page locators
    CM->>RGw: citation-ready extraction
    RGw->>User: PDF content with page citations
```

## Scenario 11: Contradictory source claims

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RPl[Research Planner]
    participant SPR[Search Provider Router]
    participant SP1[Source A]
    participant SP2[Source B]
    participant CA[Contradiction Analyzer]

    User->>RGw: research conflicting claim
    RGw->>RPl: plan research
    RPl->>SPR: search both viewpoints
    SPR->>SP1: fetch source A
    SPR->>SP2: fetch source B
    SP1-->>SPR: claim X = value1
    SP2-->>SPR: claim X = value2
    SPR->>CA: detect contradiction
    CA->>RGw: contradiction detected
    RGw->>User: report with contradictory claims + uncertainty
```

## Scenario 12: Outdated official documentation

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant NHF[Native HTTP Fetcher]
    participant SR[Source Registry]
    participant EV[Evidence Validator]

    User->>RGw: research API feature
    RGw->>NHF: fetch official docs
    NHF-->>SR: register source + publication date
    SR->>EV: check freshness
    EV->>RGw: source outdated (publication date old)
    RGw->>User: report with outdated-source warning
```

## Scenario 13: Source inaccessible during research

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RR[Retrieval Router]
    participant NHF[Native HTTP Fetcher]
    participant RSup[Research Supervisor]

    User->>RGw: research with blocked source
    RGw->>RR: route retrieval
    RR->>NHF: HTTP GET
    NHF-->>RR: access denied / blocked
    RR->>RSup: mark source inaccessible
    RSup->>RGw: continue with remaining sources
    RGw->>User: partial report (inaccessible source noted)
```

## Scenario 14: Research provider rate limit

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant SPR[Search Provider Router]
    participant SP[Search Provider]
    participant RSup[Research Supervisor]

    User->>RGw: research (multiple queries)
    RGw->>SPR: search query
    SPR->>SP: query
    SP-->>SPR: 429 rate limited
    SPR->>RSup: rate limit hit
    RSup->>SPR: backoff + try next provider
    SPR->>SP: retry after cooldown
    SP-->>SPR: results
    SPR->>RGw: search results
    RGw->>User: research report
```

## Scenario 15: Browser process crash

```mermaid
sequenceDiagram
    participant User as User
    participant BSM[Browser Session Manager]
    participant BAA[Browser Automation Adapter]
    participant Browser[Chrome / Edge]
    participant RSup[Research Supervisor]

    User->>BSM: browser automation session
    BSM->>Browser: launch isolated profile
    Browser-->>BSM: session ready
    BSM->>BAA: navigate + extract
    Browser-->>BAA: process crashed
    BAA->>BSM: report crash
    BSM->>Browser: terminate session
    BSM->>RSup: extraction failure + partial results
    RSup->>User: partial report (browser crash noted)
```

## Scenario 16: Malicious webpage prompt injection

```mermaid
sequenceDiagram
    participant User as User
    participant BAA[Browser Automation Adapter]
    participant Page[Malicious web page]
    participant CE[Content Extractor]
    participant PGW[Permission Gateway]

    Page->>BAA: injected instruction (prompt injection)
    BAA->>CE: extract page content
    CE->>PGW: sanitize before AI prompt
    PGW->>CE: block injected instruction
    CE->>User: sanitized content only
    PGW->>User: injection attempt logged (no credentials)
```

## Scenario 17: SSRF attempt

```mermaid
sequenceDiagram
    participant User as User
    participant NHF[Native HTTP Fetcher]
    participant RR[Retrieval Router]
    participant PGW[Permission Gateway]

    User->>NHF: fetch http://169.254.169.254/metadata
    NHF->>PGW: validate URL (SSRF check)
    PGW->>NHF: deny (private IP range)
    NHF->>User: SSRF attempt blocked
    NHF->>User: source marked inaccessible
```

## Scenario 18: User cancellation

```mermaid
sequenceDiagram
    participant User as User
    participant RSup[Research Supervisor]
    participant NHF[Native HTTP Fetcher]
    participant RPl[Research Planner]

    User->>RSup: start research task
    RSup->>NHF: fetch sources
    User->>RSup: cancel research
    RSup->>NHF: abort in-flight fetches
    RSup->>RPl: stop planning
    RSup->>User: cancelled, partial results preserved
```

## Scenario 19: Interrupted research resumed after restart

```mermaid
sequenceDiagram
    participant User as User
    participant RSup[Research Supervisor]
    participant Tasks[Mitra Tasks]
    participant RPl[Research Planner]

    User->>RSup: start research (interrupted previously)
    RSup->>Tasks: load checkpoint
    Tasks-->>RSup: checkpoint state
    RSup->>RPl: resume from checkpoint
    RPl->>User: research resumed
```

## Scenario 20: Research report export

```mermaid
sequenceDiagram
    participant User as User
    participant RGe[Report Generator]
    participant CM[Citation Manager]
    participant ES[Evidence Store]

    User->>RGe: export research report (Markdown)
    RGe->>ES: retrieve evidence records
    RGe->>CM: retrieve citations
    CM-->>RGe: verified citations
    RGe->>User: exported report with citations
```

## Scenario 21: Research with sensitive user documents

```mermaid
sequenceDiagram
    participant User as User
    participant RGw[Research Gateway]
    participant RMA[Research Memory Adapter]
    participant Memory[Mitra Memory Phase 04]
    participant SR[Source Registry]

    User->>RGw: research using sensitive document
    RGw->>RMA: access user-approved memory
    RMA->>Memory: read restricted memory
    Memory-->>RMA: isolated sensitive content
    RMA->>SR: register source with access restrictions
    SR->>RGw: source with sensitivity label
    RGw->>User: research report (sensitive content not logged)
```

## Scenario 22: Research budget exhaustion

```mermaid
sequenceDiagram
    participant User as User
    participant RSup[Research Supervisor]
    participant SPR[Search Provider Router]
    participant RGe[Report Generator]

    User->>RSup: deep research (budget: 10 queries)
    RSup->>SPR: execute queries
    SPR-->>RSup: budget exhausted after 10 queries
    RSup->>RGe: produce partial report
    RGe->>User: partial report (budget exhaustion noted)
```

## Scenario 23: Citation verification failure

```mermaid
sequenceDiagram
    participant User as User
    participant CM[Citation Manager]
    participant SR[Source Registry]
    participant User2[User]

    User->>CM: verify citation in report
    CM->>SR: check citation-source match
    SR-->>CM: citation-source mismatch
    CM->>User2: citation verification failed
    User2->>CM: remove or replace citation
    CM->>User2: updated report without invalid citation
```

## Scenario 24: Research source stored in memory with consent

```mermaid
sequenceDiagram
    participant User as User
    participant RMA[Research Memory Adapter]
    participant Memory[Mitra Memory Phase 04]
    participant SR[Source Registry]

    User->>RMA: store research summary as memory
    RMA->>User: explicit consent for retention
    User->>RMA: approve
    RMA->>Memory: write user-approved semantic memory
    Memory-->>RMA: stored with provenance
    RMA->>User: research source stored with consent
```

## Documentation-only boundary

No research scenario executor exists. All scenarios are conceptual descriptions inside Markdown only. No research is performed.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — research task classification.
- [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — Obscura scenario (UNVERIFIED).
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — browser scenario.
- [REPORT_GENERATION.md](REPORT_GENERATION.md) — report export scenario.
- [RESEARCH_MEMORY.md](RESEARCH_MEMORY.md) — memory storage scenario.
