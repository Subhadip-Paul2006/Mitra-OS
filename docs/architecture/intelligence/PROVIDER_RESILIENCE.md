# Provider Resilience and Failover

**Status: PROPOSED; documentation only; no resilience logic implemented.**

## Purpose

Provider health monitoring ensures provider failure does not crash Mitra Core. The system classifies failures, applies circuit breakers and bounded retries, and fails over to eligible providers without silently merging incompatible responses.

## Provider health states

- Available
- Degraded
- Rate limited
- Authentication failed
- Temporarily unavailable
- Circuit open
- Half-open
- Disabled
- Deprecated

## Health observations

- Successful inference, streaming progress, latency, error codes, rate-limit (429) responses, auth failures, timeouts, cancellation events.

## Failure classification

- Retryable: transient network error, 429 rate limit, temporary unavailability, degraded response.
- Non-retryable: authentication failed, deprecated provider, disabled provider, malformed request, unsupported capability.

## Circuit breaker

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open : failure threshold
    Open --> HalfOpen : recovery probe / timer
    HalfOpen --> Closed : success
    HalfOpen --> Open : failure
    Open --> [*] : disabled / deprecated
```

## Provider failover sequence

```mermaid
sequenceDiagram
    participant GW as Gateway
    participant P1 as Provider 1
    participant P2 as Provider 2
    GW->>P1: infer(request)
    P1-->>GW: error (rate-limited)
    GW->>GW: mark P1 degraded cooldown
    GW->>P2: infer
    P2-->>GW: response
    note over GW,P2: discard partial P1 output return P2 response
```

## Retry eligibility decision tree

```mermaid
flowchart TD
    Fail[Request failed] --> Type{Retryable?}
    Type -- No --> NR[Non-retryable: return error]
    Type -- Yes --> Budget{Retry budget remaining?}
    Budget -- No --> NR
    Budget -- Yes --> Backoff[Exponential backoff + jitter]
    Backoff --> Retry["Retry (new attempt)"]
    Retry -->|still failing| Type
```

Do not silently merge incompatible responses from different models.

## Retry policy

- Bounded retries with retry budget per request.
- Exponential backoff with jitter.
- Provider cooldown after failures.
- Avoid retry storms and synchronized provider switching.
- Retry creates a new attempt, not a reopened terminal task (consistent with Phase 02 task lifecycle).

## Failover selection

- After hard filters and scoring, select next eligible candidate on provider failure.
- Cancellation propagates through the gateway and provider execution lifecycle.
- Do not silently merge incompatible responses from different models.

## Streaming failure recovery

- If a provider fails after partially streaming a response, discard the partial output; do not present it as complete.
- Bounded recovery: attempt failover within the request deadline; otherwise return an error with provenance.
- Partial responses are never resumed with a different model.

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — retry/failover is gateway responsibility #15.
- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — credential health feeds health states.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — cooldown and backoff on rate limits.
- [AI_SECURITY.md](AI_SECURITY.md) — provider trust boundaries.
