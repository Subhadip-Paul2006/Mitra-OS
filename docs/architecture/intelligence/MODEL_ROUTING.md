# Multi-Model Routing

**Status: PROPOSED; documentation only; no routing engine implemented.**

## Purpose

The model routing engine selects a model and provider for each AI request. It considers task category, complexity, capabilities, user preference, provider availability, remaining legitimate quota, privacy restrictions, context requirements, latency, output requirements, device resource state, network availability, and recent provider failures.

## Routing pipeline

```mermaid
flowchart TB
    Req[Inference request] --> Filters[Hard eligibility filters]
    Filters -->|pass| Candidates[Candidate set]
    Candidates -->|none| Decline[Decline / deterministic / local]
    Candidates -->|candidates| Score[Configurable scoring policy]
    Score -->|rank| Tie[Deterministic tie-break]
    Tie -->|best| Select[Provider + credential + quota]
    Select --> Execute[Inference execution]
    Execute -->|fail| Failover[Automatic fallback to next eligible candidate]
    Failover --> Execute
```

## Hard-filter decision tree

```mermaid
flowchart TD
    Req[Request] --> F1[Required capability?]
    F1 -- No --> UR[Unsupported request]
    F1 -- Yes --> F2[Privacy eligible?]
    F2 -- No --> DL[Decline / local only]
    F2 -- Yes --> F3[Free-tier eligible?]
    F3 -- No --> DE[Decline]
    F3 -- Yes --> F4[Available quota?]
    F4 -- No --> DE
    F4 -- Yes --> F5[Provider healthy?]
    F5 -- No --> NP[Next provider]
    NP --> F5
    F5 -- Yes --> F6[Context compatible?]
    F6 -- No --> DE
    F6 -- Yes --> F7[Authorized?]
    F7 -- No --> DE
    F7 -- Yes --> S[Score & select]
```

## Candidate scoring workflow

```mermaid
flowchart LR
    C1[Expected quality] --> S[Score]
    C2[Latency] --> S
    C3[Token efficiency] --> S
    C4[Provider reliability] --> S
    C5[Remaining quota] --> S
    C6[Resource consumption] --> S
    S --> W[Configurable weights — illustrative, not measured]
    W --> T[Deterministic tie-break]
    T --> B[Best candidate]
```

All weights are UNVERIFIED placeholders. Do not fabricate measured weights or model performance scores.

## Hard eligibility filters (all must pass)

1. Required capability — model must support the task's required capabilities.
2. Privacy eligibility — model/provider must be allowed for the data classification.
3. Free-tier eligibility — route must be eligible for the free tier under the credential's scope.
4. Available quota — remaining quota must cover the estimated request.
5. Provider health — provider must not be disabled, deprecated, or circuit-open.
6. Context compatibility — context window must fit the prepared context.
7. Authorization — the credential and scope must be authorized for the action.

## Scoring policy (configurable; weights are proposed, not measured)

After filtering, score candidates on:

- Expected response quality (illustrative; not measured)
- Latency (illustrative)
- Token efficiency (illustrative)
- Provider reliability (illustrative)
- Remaining quota (illustrative)
- Resource consumption (illustrative)

Proposed scoring formula (illustrative only; no measured weights):

```
score = w_quality * quality + w_latency * (1/latency)
      + w_efficiency * efficiency + w_reliability * reliability
      + w_quota * remaining_quota - w_resource * resource_consumption
```

All weights are UNVERIFIED placeholders. Do not fabricate measured weights or model performance scores.

## Deterministic tie-breaking

When scores are equal within tolerance, break ties deterministically by:

1. Provider health (most recent successful inference).
2. Remaining quota (highest first).
3. Provider identifier (lexicographic, stable).
4. Model identifier (lexicographic, stable).

## Supported selection modes

- Automatic model selection (router-chosen).
- User-selected model (owner override).
- Task-specific model preferences (per-routing-profile).
- Model pinning (fixed model for a task or user).
- Automatic fallback (next eligible candidate on failure).
- Provider exclusion (owner-disabled provider).
- Offline mode (local inference only; no network providers).
- Privacy-restricted mode (local or approved providers only).

## Hard-filter decision tree

```
[Request] --> [Required capability?] --No--> [Unsupported request]
              --Yes--> [Privacy eligible?] --No--> [Decline / local only]
                        --Yes--> [Free-tier eligible?] --No--> [Decline]
                                  --Yes--> [Available quota?] --No--> [Decline / defer]
                                                --Yes--> [Provider healthy?] --No--> [Next provider]
                                                           --Yes--> [Context compatible?] --No--> [Decline]
                                                                         --Yes--> [Authorized?] --No--> [Decline]
                                                                                                   --Yes--> [Score & select]
```

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — routing is gateway responsibility #6–7.
- [MODEL_CAPABILITY_REGISTRY.md](MODEL_CAPABILITY_REGISTRY.md) — candidate capabilities.
- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — credential selection.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — quota admission.
- [PROVIDER_RESILIENCE.md](PROVIDER_RESILIENCE.md) — provider health.
- [AI_SECURITY.md](AI_SECURITY.md) — privacy eligibility.
- [SPECIALIZED_ROUTING.md](SPECIALIZED_ROUTING.md) — per-profile routing policies.
