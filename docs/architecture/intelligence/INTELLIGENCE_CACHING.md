# Intelligence Caching Architecture

**Status: PROPOSED; documentation only; no cache implemented.**

## Purpose

Evaluate exact request caching, semantic response caching, provider metadata caching, model capability caching, retrieval result caching, prompt caching, and in-flight request deduplication.

## Cache key factors

Cache keys must account for:

- Model version
- Provider
- System instructions
- User context
- Privacy scope
- Tool availability
- Data freshness
- Output requirements

## Documented policies

| Policy | Description |
|---|---|
| TTL policies | Per-cache-type time-to-live; shorter for freshness-sensitive data. |
| Cache invalidation | Invalidate on model change, provider change, privacy-scope change, data staleness. |
| Memory limits | Cap in-memory cache size; evict LRU. |
| Disk limits | Cap disk cache; evict on pressure. |
| User isolation | Never reuse cached responses across users or security scopes without explicit authorization. |
| Sensitive-data restrictions | Do not cache medical guidance, credentials, or sensitive personal information by default. |
| Stale response handling | Do not reuse stale information for weather, schedules, prices, or live events. |
| Cache bypass | Allow bypass for sensitive, freshness-critical, or unauthorizable requests. |

## Semantic caching

Evaluate whether semantic caching is justified for the initial implementation or should remain optional. It introduces correctness risk (similar ≠ identical) and privacy risk.

## Cache lookup and inference flow

```mermaid
flowchart TB
    Req[Request] --> Key[Compute cache key]
    Key --> Lookup{Cache hit?}
    Lookup -- Yes --> Fresh{Fresh & authorized?}
    Fresh -- Yes --> Cached[Return cached response]
    Fresh -- No --> Infer[Run inference]
    Lookup -- No --> Infer
    Infer --> Store[Store in cache if cacheable]
    Store --> Cached
    Cached --> Provenance[Return with provenance]
```

## Cache invalidation workflow

```mermaid
flowchart TD
    Trigger[Invalidation trigger] --> Type{Trigger type?}
    Type -- Model change --> InvModel[Invalidate model-scoped cache]
    Type -- Provider change --> InvProv[Invalidate provider-scoped cache]
    Type -- Privacy-scope change --> InvPriv[Invalidate scope-scoped cache]
    Type -- Data stale --> InvStale[Invalidate by TTL / freshness]
    Type -- User isolation --> InvUser[Invalidate user-scoped cache]
```

## Cache eligibility decision tree

```mermaid
flowchart TD
    Req[Request] --> Sensitive{Sensitive/medical data?}
    Sensitive -- Yes --> NoCache[Do not cache]
    Sensitive -- No --> Freshness{Freshness-critical?}
    Freshness -- Yes --> NoCache
    Freshness -- No --> Authorized{Cross-user scope authorized?}
    Authorized -- No --> NoCache
    Authorized -- Yes --> Cacheable[Cache eligible]
    Cacheable --> TTL[Apply TTL policy]
```

## In-flight request deduplication sequence

```mermaid
sequenceDiagram
    participant C as Caller
    participant G as Gateway
    participant D as Dedup cache
    C->>G: request A
    G->>D: register in-flight A
    C->>G: request A (duplicate)
    G->>D: in-flight A exists?
    D-->>G: yes
    G-->>C: wait for A result
    G->>P: provider inference (single call)
    P-->>G: response
    G-->>C: response to both callers
    G->>D: remove in-flight A
```

Never reuse cached responses across users or security scopes without explicit authorization.

## Related

- [CONTEXT_MANAGEMENT.md](CONTEXT_MANAGEMENT.md) — retrieval result caching.
- [TOKEN_OPTIMIZATION.md](TOKEN_OPTIMIZATION.md) — exact and semantic caching.
- [AI_SECURITY.md](AI_SECURITY.md) — cross-user cache leakage.
