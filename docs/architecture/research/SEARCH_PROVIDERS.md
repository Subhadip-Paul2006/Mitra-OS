# Search Providers

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a search provider abstraction for research discovery. Does not assume unrestricted free search APIs exist. All provider evaluations are illustrative; actual provider terms, rate limits, and free-tier eligibility must be verified before integration.

## Search provider categories

| Category | Examples | Official access method | API availability | Authentication | Free-tier eligibility | Notes |
|----------|----------|----------------------|------------------|----------------|----------------------|-------|
| General web search | Search engines | Provider API / HTML | Varies | API key / none | Varies | Terms of use must be reviewed |
| Official documentation search | Vendor docs sites | Site search / API | Varies | Often none | Often free | Preferred for technical research |
| GitHub search | GitHub | GitHub API | Yes | Token for higher limits | Rate-limited free | Repository research |
| Academic search | Academic metadata services | OAI-PMH / API | Varies | Often none | Often free | Respect publisher restrictions |
| Public dataset catalogs | Dataset registries | API / catalog | Varies | Often none | Often free | Dataset discovery |
| News search | News providers | API / RSS | Varies | API key | Varies | Freshness validation |
| Authorized connector-based search | GitHub connector, Drive connector | Via Mitra Connect | Via connector | Via OAuth | Via connector | Requires connector authorization |
| Local indexed documents | Local file index | Local index | Local | None | Free | Phase 04 memory index |

## Search provider abstraction

### SearchRequest

| Field | Type | Description |
|-------|------|-------------|
| query | string | Search query text |
| profile | ResearchProfile | Research profile governing limits |
| source_categories | list | Allowed source categories |
| max_results | integer | Maximum results (configurable) |
| freshness | optional date | Minimum freshness requirement |
| language | optional string | Preferred language |
| budget | SearchBudget | Per-query budget allocation |

### SearchResult

| Field | Type | Description |
|-------|------|-------------|
| result_id | string | Globally unique result identity |
| source_id | string | Reference to source registry entry |
| title | string | Result title |
| url | string | Canonical URL |
| snippet | string | Search-provided snippet |
| relevance_score | optional float | Provider relevance (not calibrated) |
| retrieval_method | string | How the result was retrieved |
| provenance | object | Query + provider + timestamp |

### SourceCandidate

| Field | Type | Description |
|-------|------|-------------|
| url | string | Candidate source URL |
| category | string | Source category |
| estimated_access | string | Direct / API / browser / blocked |
| trust_signal | optional string | Official domain, publisher, etc. |

### SearchProvider

| Method | Description |
|--------|-------------|
| search(request) | Returns SearchResult list within budget |
| estimate_cost(query) | Returns estimated query cost |
| supports_category(category) | Whether provider handles category |
| rate_limit_status() | Returns remaining quota |
| free_tier_eligible() | Whether free tier applies |

### SearchBudget

| Field | Type | Description |
|-------|------|-------------|
| max_queries | integer | Maximum queries per research task |
| max_results_per_query | integer | Maximum results per query |
| token_budget | integer | Token budget for result processing |
| time_budget | seconds | Time budget for search phase |

### SearchError

| Code | Meaning | Handling |
|------|---------|----------|
| rate_limited | Provider rate limit exceeded | Backoff; try next provider |
| auth_required | Authentication required | Surface to user; no silent credential access |
| terms_blocked | Terms of use block automated access | Decline; human intervention |
| unavailable | Provider unavailable | Failover to next eligible provider |
| budget_exceeded | Search budget exhausted | Stop search; produce partial results |
| no_results | No results returned | Expand query or report insufficient evidence |

## Source evaluation checklist

For each source, evaluate:

- Official access method (API vs HTML scraping vs connector).
- API availability and stability.
- Authentication requirements (never silently access credentials).
- Free-tier eligibility (never assume; verify provider terms).
- Rate limits (respect provider limits; backoff on 429).
- Terms of use (comply; no unauthorized scraping).
- Result metadata quality (title, URL, date, author).
- Search quality and freshness.
- Privacy implications (no sensitive query leakage).
- Windows/Rust integration feasibility.

## Documentation-only boundary

No search provider router, provider implementation, or search budget enforcer exists. All contracts are illustrative Rust trait sketches inside Markdown only. No live search API calls are made.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — retrieval strategy hierarchy.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — per-profile retrieval budgets.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budgets and stopping.
- [OBSCURA_INTEGRATION.md](OBSCURA_INTEGRATION.md) — Obscura as a retrieval option (UNVERIFIED).
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — browser-assisted retrieval.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
