# Free-Tier Quota Management

**Status: PROPOSED; documentation only; no quota manager implemented.**

## Purpose

Mitra OS enforces a strict zero-cost inference mode. The system fails closed when free-tier eligibility cannot be established and never silently switches to paid inference.

## Quota dimensions

- Requests per minute.
- Tokens per minute.
- Requests per day.
- Tokens per day.
- Concurrent requests.
- Model-specific quotas.
- Provider-specific quotas.
- Project-specific quotas.
- Account-specific quotas.

## Quota management operations

| Operation | Description |
|---|---|
| Local usage estimation | Estimate tokens/requests locally before calling a provider. Not authoritative. |
| Provider-reported usage reconciliation | Reconcile local estimates with provider-reported usage when available. |
| Quota reservation | Reserve quota before execution within a reset window. |
| Concurrent request accounting | Count in-flight requests against concurrent limits. |
| Reservation expiration | Release unused reservations after a bounded TTL. |
| Quota release | Return consumed and unused units on completion or cancellation. |
| Clock and reset-window handling | Track reset windows; tolerate clock drift conservatively. |
| Rate-limit response handling | On 429/retry-after, enter cooldown with bounded backoff. |
| Cooldown periods | Provider/credential cooldown after rate-limit events. |
| Backoff | Exponential backoff with jitter; bounded retries. |
| Quota exhaustion | Decline or defer; offer deterministic/local/reduced mode; never paid fallback. |
| Unknown quota behavior | Fail closed; do not assume a local estimate is authoritative. |

## Failure order when all eligible free providers are unavailable

1. Attempt deterministic execution where applicable.
2. Attempt approved local inference if resources permit.
3. Offer a reduced-complexity execution mode where appropriate.
4. Defer eligible non-urgent tasks with authorization.
5. Notify the user that AI inference is unavailable.

Never silently switch to paid inference.

## Free-tier eligibility decision tree

```mermaid
flowchart TD
    Req[Request] --> Q1[Free-tier eligible?]
    Q1 -- No --> D1[Decline / deterministic / local]
    Q1 -- Yes --> Q2[Quota available?]
    Q2 -- No --> D2[Cooldown / defer / notify]
    Q2 -- Yes --> R[Reserve quota]
    R --> E[Execute]
    E --> Release[Release quota on completion]
```

## Quota exhaustion flow

```mermaid
flowchart TD
    Exh[Quota exhausted] --> Det[Deterministic applicable?]
    Det -- Yes --> DExec[Deterministic execution]
    Det -- No --> Local[Local inference permitted?]
    Local -- Yes --> LExec[Local inference]
    Local -- No --> Reduced[Reduced-complexity mode?]
    Reduced -- Yes --> RExec[Reduced mode]
    Reduced -- No --> Defer[Defer / notify unavailable]
```

## Rate-limit recovery workflow

```mermaid
flowchart TD
    RL[429 / rate-limited] --> Record[Record cooldown]
    Record --> Backoff[Backoff with jitter]
    Backoff --> Retry{Retry within budget?}
    Retry -- Yes --> RetryExec[Retry]
    Retry -- No --> Circuit[Circuit open if repeated]
    Circuit --> Failover[Failover to next eligible provider]
```

Never silently switch to paid inference.

## Related

- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — per-credential quota scopes.
- [PROVIDER_RESILIENCE.md](PROVIDER_RESILIENCE.md) — cooldown and circuit breakers.
- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — quota admission is gateway responsibility #9.
- [AI_SECURITY.md](AI_SECURITY.md) — no quota circumvention.
