# Intelligence Observability

**Status: PROPOSED; documentation only; no dashboard implemented.**

## Purpose

Monitoring and usage accounting for the intelligence gateway. Distinguish measured metrics from estimated metrics; never fabricate monetary savings.

## Metrics

| Metric | Type | Notes |
|---|---|---|
| Requests per provider | Measured | Counter |
| Requests per model | Measured | Counter |
| Input tokens | Measured | Per request |
| Output tokens | Measured | Per request |
| Reasoning tokens | Measured where available | Not all providers report |
| Cache hit rate | Measured | Exact + semantic |
| Inference latency | Measured | End-to-end |
| Time to first token | Measured | Streaming only |
| Failure rate | Measured | Per provider/model |
| Retry count | Measured | Per request |
| Failover count | Measured | Per request |
| Rate-limit events | Measured | 429 responses |
| Quota utilization | Estimated | Local estimate, not authoritative |
| Context compression ratio | Estimated | Before/after tokens |
| Deterministic execution rate | Measured | Requests bypassing AI |
| Local inference memory consumption | Measured | Local models only |
| Cancellation latency | Measured | Time to stop |
| Unauthorized paid request prevention | Measured | Blocked paid attempts |

## Intelligence observability pipeline

```mermaid
flowchart TB
    Req[Inference request] --> GW[Gateway]
    GW -->|metrics| Obs[Observability]
    Obs -->|per provider| MP[Requests per provider]
    Obs -->|per model| MM[Requests per model]
    Obs -->|tokens| TK[Input / output / reasoning tokens]
    Obs -->|latency| LT[Inference latency / TTFT]
    Obs -->|failures| FL[Failure rate / retries / failovers]
    Obs -->|quota| QU["Quota utilization (estimated)"]
    Obs -->|cache| CH[Cache hit rate]
    Obs -->|det| DE[Deterministic execution rate]
    MP --> Dash[Local dashboard — conceptual]
    MM --> Dash
    TK --> Dash
    LT --> Dash
    FL --> Dash
    QU --> Dash
    CH --> Dash
    DE --> Dash
```

## Usage accounting sequence

```mermaid
sequenceDiagram
    participant GW as Gateway
    participant UA as Usage accounting
    participant Dash as Dashboard
    GW->>UA: record request (provider, model, tokens)
    GW->>UA: record cache hit / miss
    GW->>UA: record latency, failure, retry, failover
    UA->>UA: aggregate per reset window
    UA-->>Dash: expose metrics (measured vs estimated)
```

- Distinguish measured metrics from estimated metrics.
- Never fabricate monetary savings; synthetic data only when clearly labeled.

## Local intelligence dashboard (conceptual)

- Provider health
- Model usage
- Remaining estimated quota
- Token consumption
- Task categories
- Resource utilization
- Recent failures
- Estimated cost avoidance where measurable (synthetic data only, clearly labeled)

## Invariant

Never fabricate monetary savings. Use synthetic example data only when clearly labeled.

## Related

- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — quota utilization feeds observability.
- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — usage accounting is gateway responsibility #17.
- [AI_SECURITY.md](AI_SECURITY.md) — logging restrictions (no secrets in metrics).
