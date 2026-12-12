# Intelligence Gateway

**Status: PROPOSED; documentation only; no runtime component implemented.**

## Purpose

The intelligence gateway is the single, provider-independent entry point for every AI inference request in Mitra OS. It decouples Mitra Core and higher-level subsystems from provider-specific APIs so that providers, models, and credentials can be replaced without redesigning the runtime. AI inference is optional — deterministic local handling is preferred wherever possible.

## Guiding invariants

1. AI inference is optional for deterministic tasks.
2. No dependency on a single AI provider.
3. No hardcoded permanent model selection.
4. No unauthorized paid inference.
5. No quota circumvention.
6. No automatic billing activation.
7. No permanent loading of large local models on 4 GB devices.
8. No direct model authority over privileged operations.
9. No unnecessary transmission of personal information.
10. Every inference request must have bounded execution.
11. Provider failure must not crash Mitra Core.
12. Model responses must be treated as untrusted data.
13. External tool execution requires independent authorization.
14. Medical requests require specialized safety handling.
15. Model capabilities must be independently verified.
16. Provider configuration must be replaceable without redesigning the runtime.

## Responsibilities

| # | Responsibility | Description |
|---|----------------|-------------|
| 1 | Request normalization | Convert varied user inputs into a bounded, typed inference request envelope. |
| 2 | Intent classification | Classify whether the request is deterministic, simple AI, complex reasoning, coding, research, multimodal, medical, or unsupported. |
| 3 | Task complexity classification | Assign a complexity tier used by the model router for candidate scoring. |
| 4 | Context preparation | Assemble context layers 0–5 within token budgets (see [CONTEXT_MANAGEMENT.md]). |
| 5 | Privacy filtering | Redact sensitive data according to data classification before any provider sees it (see [AI_SECURITY.md]). |
| 6 | Model selection | Choose a candidate model via capability registry and routing policy. |
| 7 | Provider selection | Choose an eligible provider via hard filters and scoring policy. |
| 8 | Credential selection | Pick a credential matching provider, account, scope, and health (see [CREDENTIAL_MANAGEMENT.md]). |
| 9 | Quota admission | Reserve quota before execution; fail closed if eligibility cannot be established (see [QUOTA_MANAGEMENT.md]). |
| 10 | Inference execution | Invoke the provider adapter within bounded time and cancellation scope. |
| 11 | Streaming | Stream tokens back to the caller with bounded buffering and cancellation propagation. |
| 12 | Response normalization | Map provider-specific responses into a common response contract. |
| 13 | Structured output validation | Validate JSON, classification, extraction, and tool-call shapes against schemas. |
| 14 | Tool-call validation | Validate tool arguments; never let the model authorize its own actions. |
| 15 | Retry and failover | Apply bounded retries, circuit breakers, and provider failover (see [PROVIDER_RESILIENCE.md]). |
| 16 | Cancellation | Propagate cancellation through gateway and provider lifecycle. |
| 17 | Usage accounting | Record input/output/reasoning tokens, cache hits, latency, failures per provider/model. |
| 18 | Observability | Emit metrics for the intelligence dashboard (see [INTELLIGENCE_OBSERVABILITY.md]). |

## Conceptual Rust interfaces (illustrative only)

```rust
// Illustrative documentation only. Not executable, not selected APIs.

pub trait AiGateway {
    async fn infer(&self, req: InferenceRequest, cx: CancellationScope)
        -> Result<InferenceResponse, GatewayError>;
}

pub trait AiProvider {
    fn descriptor(&self) -> ProviderDescriptor;
    async fn infer(&self, req: NormalizedRequest, cx: CancellationScope)
        -> Result<NormalizedResponse, ProviderError>;
    async fn health(&self) -> ProviderHealth;
}

pub trait ModelRouter {
    fn select(&self, ctx: RoutingContext) -> Result<RouteDecision, RoutingError>;
}

pub trait QuotaManager {
    fn reserve(&self, estimate: QuotaEstimate, window: ResetWindow)
        -> Result<QuotaLease, QuotaError>;
    fn release(&self, lease: QuotaLease, consumed: ConsumedUnits);
}

pub trait CredentialStore {
    fn lookup(&self, ref_: CredentialRef) -> Result<CredentialHandle, CredentialError>;
}

pub trait ContextManager {
    fn assemble(&self, layers: ContextLayers, budget: TokenBudget)
        -> Result<PreparedContext, ContextError>;
}

pub trait ResponseValidator {
    fn validate(&self, resp: NormalizedResponse, schema: &Schema)
        -> Result<ValidatedResponse, ValidationError>;
}

pub trait InferenceSupervisor {
    fn supervise(&self, task: InferenceTask) -> SupervisionHandle;
    fn cancel(&self, correlation_id: CorrelationId);
}
```

## Ownership, concurrency, and cancellation

- The gateway owns the inference request lifecycle from admission to response or terminal error.
- Every request carries a correlation ID, deadline, cancellation scope, resource lease, and sanitized provenance (no raw secrets).
- Cancellation is hierarchical: cancelling a request propagates to the provider adapter, the in-flight network call, and any child retries.
- Providers are isolated: one provider's failure or slow stream must not block another.
- Concurrency is bounded by the quota manager's concurrent-request accounting and the resource manager's admission.
- The core runtime communicates with the gateway through stable contracts, never through provider-specific APIs.

## Integration with Mitra Core

```mermaid
flowchart TB
    Core[Mitra Core] -->|bounded intent| Gateway[AiGateway]
    Gateway -->|1. normalize| Norm[Request normalization]
    Gateway -->|2. classify| Intent[Intent classification]
    Gateway -->|3. route| Router[ModelRouter]
    Router -->|filter + score| Selection[Model + provider selection]
    Selection -->|4. cred| Cred[CredentialStore]
    Selection -->|5. quota| Quota[QuotaManager]
    Selection -->|6. context| Ctx[ContextManager]
    Selection -->|7. execute| Provider[AiProvider]
    Provider -->|provider API| Ext[External model API]
    Provider -->|8. stream| Stream[Streaming response]
    Stream -->|9. normalize| RespNorm[Response normalization]
    RespNorm -->|10. validate| Validate[ResponseValidator]
    Validate -->|11. tool-check| ToolCheck[Tool-call validation]
    ToolCheck --> Core
    Gateway -->|17. account| Acct[Usage accounting]
    Gateway -->|18. observe| Obs[Observability]
    Gateway -->|15. retry/failover| Failover[Retry & failover]
    Gateway -->|16. cancel| Cancel[Cancellation]
    Core -->|permission| Gate[Independent permission gate]
    Gate -->|authorize| ToolCheck
```

- Mitra Core submits a bounded intent; the gateway returns a normalized response with provenance.
- The permission gate, not the model, decides consequential actions.
- All interfaces remain illustrative documentation until the owner authorizes implementation.
- The permission gate, not the model, decides consequential actions.
- All interfaces remain illustrative documentation until the owner authorizes implementation.

## Related

- [MODEL_ROUTING.md](MODEL_ROUTING.md) — candidate filtering and scoring.
- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — secure credential handling.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — free-tier enforcement.
- [CONTEXT_MANAGEMENT.md](CONTEXT_MANAGEMENT.md) — context assembly and budgets.
- [PROVIDER_RESILIENCE.md](PROVIDER_RESILIENCE.md) — health, circuit breakers, failover.
- [AI_SECURITY.md](AI_SECURITY.md) — trust boundaries and sensitive-data routing.
