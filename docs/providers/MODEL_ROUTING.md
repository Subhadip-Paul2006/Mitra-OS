# Model routing

## Decision order

```mermaid
flowchart TD
    Request[Bounded request] --> Local{Deterministic local handler?}
    Local -- Yes --> Handle[Handle offline]
    Local -- No --> Sensitive{Sensitive data allowed to leave?}
    Sensitive -- No --> OnDevice{Suitable local model available?}
    OnDevice -- Yes --> LocalModel[Lazy local inference]
    OnDevice -- No --> Decline[Explain unavailable route]
    Sensitive -- Yes --> Quota{Verified free quota and consent?}
    Quota -- No --> Decline
    Quota -- Yes --> Provider[Optional provider adapter]
    Provider --> Validate[Validate bounded response]
    Validate --> Result[Return result with provenance]
```

Mitra Brain owns routing but not the final permission decision for tool actions. Every adapter advertises capabilities, context/output limits, auth, privacy and a free-tier verification date. Unknown price or quota fails closed. Rate limits use bounded backoff; an exhausted route may use another verified zero-cost route only if privacy and consent permit. There is no paid fallback or account rotation to evade quotas.

No provider is implemented. Acceptance requires current official terms, cost tests, quota exhaustion tests, cancellation, data-leak review and 4 GB profile measurement. See [provider specification](PROVIDER_SPECIFICATION.md), [free-tier policy](FREE_TIER_POLICY.md) and [registry](../../registry/providers.toml).
