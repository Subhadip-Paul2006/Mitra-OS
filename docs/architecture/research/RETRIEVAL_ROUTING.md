# Retrieval Routing

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a cost-aware retrieval strategy hierarchy for research content access. This is a proposed strategy, not a guarantee that every website supports each mode.

## Preferred retrieval sequence

1. **Authorized native HTTP retrieval** for accessible static content.
2. **Structured APIs** when available and appropriate.
3. **Obscura-assisted retrieval** when supported and justified (UNVERIFIED — project identity ambiguous; see OBSCURA_INTEGRATION.md).
4. **Authorized browser automation** for dynamic content requiring JavaScript/interaction.
5. **Human intervention** when authentication or interaction cannot safely be automated.

## Retrieval routing diagram

```mermaid
flowchart TD
    Req[Retrieval request: URL + research context] --> D1[Static, directly accessible?]
    D1 -- Yes --> HTTP[Native HTTP Fetcher]
    D1 -- No --> D2[Structured API available?]
    D2 -- Yes --> API[Structured API retrieval]
    D2 -- No --> D3[Obscura supported + justified?]
    D3 -- Yes --> OB[Obscura Adapter UNVERIFIED]
    D3 -- No --> D4[Dynamic / JS-required content?]
    D4 -- Yes --> BR[Authorized browser automation]
    D4 -- No --> HI[Human intervention]
    HTTP --> S[Content Extractor]
    API --> S
    OB --> S
    BR --> S
    HI --> U[User retrieves manually]
    S --> E[Extraction provenance recorded]
```

## Retrieval fallback diagram

```mermaid
flowchart TD
    Start[Attempt retrieval] --> Mode1[Mode 1: Native HTTP]
    Mode1 -->|Success| Done[Content extracted]
    Mode1 -->|Fail: blocked / auth / JS required| Mode2[Mode 2: Structured API]
    Mode2 -->|Success| Done
    Mode2 -->|Fail: no API / rate limited| Mode3[Mode 3: Obscura-assisted UNVERIFIED]
    Mode3 -->|Success| Done
    Mode3 -->|Fail: not supported / ambiguous| Mode4[Mode 4: Authorized browser]
    Mode4 -->|Success| Done
    Mode4 -->|Fail: auth / interaction blocked| Mode5[Mode 5: Human intervention]
    Mode5 -->|User provides| Done
    Mode5 -->|User declines| Blocked[Source marked inaccessible]
```

## Retrieval eligibility

| Factor | Consideration |
|--------|---------------|
| Content type | HTML, Markdown, plain text, JSON, XML, PDF, DOCX, image, video |
| Access restrictions | Paywall, login required, region-blocked, robots.txt |
| Authentication | OAuth, API key, session cookie; never silent credential access |
| Rate limits | Per-provider limits respected; backoff on 429 |
| Terms of use | Automated access permitted? Scraping allowed? |
| Redirect handling | Follow redirects within same domain; validate redirect chains |
| Timeout | Configurable per source; bounded waits |
| Response size limits | Configurable max bytes; truncate oversized content |
| Compression | gzip/deflate support; decompress before extraction |
| Character encoding | Detect/validate encoding; UTF-8 preferred |
| Retry policies | Exponential backoff with jitter; bounded retries |
| Cache eligibility | Cacheable per cache headers; TTL-based; stale-while-revalidate |
| Cancellation | Cancellation token propagated; abort on user cancellation |
| Rate limiting | Per-source and per-provider rate limiter |

## Source access restrictions

| Restriction | Handling |
|-------------|----------|
| Paywall | Mark as inaccessible; human intervention |
| Login required | Authorized browser only; explicit user approval |
| Region-blocked | Mark as inaccessible; no circumvention |
| robots.txt disallow | Respect; do not retrieve |
| CAPTCHA / MFA | No bypass; human intervention or decline |
| Terms prohibit scraping | Decline; no unauthorized retrieval |
| Dynamic JavaScript content | Authorized browser automation; consent required |

## Documentation-only boundary

No retrieval router, HTTP fetcher, API client, or browser retriever exists. All behavior is conceptual guidance inside Markdown only. No live HTTP requests are made.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — search provider abstraction.
- [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — Obscura retrieval option (UNVERIFIED).
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — authorized browser automation.
- [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — content extraction pipelines.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
