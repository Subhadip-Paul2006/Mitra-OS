# Future Implementation Contract — AI Intelligence

**Status: PROPOSED; implementation NOT AUTHORIZED.**
All code examples are illustrative Rust-like pseudocode inside Markdown. No executable component is implemented.

## Proposed module boundaries

| Module | Owns | Depends on |
|---|---|---|
| `intelligence::gateway` | Request normalization, intent classification, routing orchestration | config, router, quota, credential, context, validator |
| `intelligence::router` | Hard-filter eligibility, scoring policy, tie-breaking, fallback | capability registry, provider health |
| `intelligence::provider` | Provider adapter trait and registry | gateway contracts only |
| `intelligence::quota` | Quota reservation, release, accounting, cooldown | config, clock |
| `intelligence::credential` | Credential store, references, health, rotation | DPAPI/crypto (candidate) |
| `intelligence::context` | Context layer assembly, budgets, compression | token estimator |
| `intelligence::cache` | Exact/semantic cache, invalidation, deduplication | storage adapter |
| `intelligence::validator` | Schema/type/required-field/output-size validation | schemas |
| `intelligence::supervisor` | Cancellation, retries, circuit breaker, bounded execution | tasks, resources |

## Core dependencies

Core must not import provider, connector, browser, or voice implementations. Capability adapters depend inward on typed gateway contracts.

## Illustrative Rust traits

```rust
// Illustrative documentation only; not executable or selected APIs.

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

## Inference request and response schemas (illustrative)

```
InferenceRequest {
  correlation_id: CorrelationId,
  task_category: TaskCategory,
  complexity: Complexity,
  context: PreparedContext,
  output_schema: Option<Schema>,
  privacy_scope: PrivacyScope,
  deadline: Deadline,
  cancellation: CancellationToken,
  provenance: SanitizedProvenance, // no raw secrets
}

InferenceResponse {
  correlation_id: CorrelationId,
  output: ResponseOutput, // text / json / tool_request / refusal / error
  model_id: ModelId,
  provider_id: ProviderId,
  tokens_used: TokenUsage, // input/output/reasoning where reported
  latency_ms: u64,
  provenance: ResponseProvenance,
  cache_hit: bool,
}
```

## Routing contracts

- Hard eligibility filters applied before scoring (capability, privacy, free-tier, quota, provider health, context compatibility, authorization).
- Configurable scoring policy with deterministic tie-breaking.
- Automatic fallback to next eligible candidate on failure.
- User-selected model and model pinning supported as overrides.

## Quota accounting contracts

- Reserve before execution; release on completion/cancellation.
- Fail closed when eligibility cannot be established.
- No paid fallback; no automatic billing activation.

## Credential handling contracts

- Opaque references at runtime; raw keys never in memory longer than necessary.
- Credential health tracked; failed credentials disabled; rotation supported.
- Multiple credentials for legitimate separation and failover, not quota circumvention.

## Cancellation semantics

- Hierarchical: cancelling a request propagates to provider adapter, network call, and child retries.
- Reserved stop capacity under pressure.
- Quota released on cancellation; partial output discarded.

## Error classifications

- Retryable: transient network, 429, temporary unavailability, degraded.
- Non-retryable: auth failed, deprecated/disabled provider, malformed request, unsupported capability.
- Unknown external outcome → RecoveryRequired (consistent with Phase 02); never blindly replay.

## Privacy invariants

- No raw API keys in source, examples, logs, Graphify indexes, Archify artifacts, task payloads, or crash reports.
- Sensitive data redacted before provider transmission.
- Medical data never sent to unapproved free providers.
- No cross-user cache reuse without authorization.

## Security invariants

- Model cannot authorize its own actions; independent permission gate decides.
- Model responses treated as untrusted data.
- Provider failure does not crash Mitra Core (failure isolation).
- Unknown policy denies.

## Resource limits

- Every inference request bounded by deadline, cancellation scope, resource lease, and quota lease.
- Concurrent requests bounded by quota accounting and resource admission.
- 4 GB device: no permanently loaded large local model; local inference requires explicit admission.

## Required tests (future)

- Gateway contract tests, routing hard-filter tests, tie-break determinism tests.
- Quota reservation/release/exhaustion tests; fail-closed tests.
- Credential store tests; raw-key exclusion tests.
- Context compression tests; Layer-0 preservation tests.
- Response validator tests; malformed-output rejection tests.
- Tool-call permission tests; model self-authorization prevention.
- Circuit breaker and failover tests; retry budget tests.
- Local inference resource admission tests on 4 GB hardware.
- Medical safety validation tests; prohibited-action decline tests.
- Prompt injection containment tests; sensitive-data leakage tests.

## Required benchmarks (future)

- 4 GB peak memory and latency for local inference admission.
- Gateway inference latency and time to first token.
- Cancellation latency.
- Cache hit rate and context compression ratio.
- All numeric targets UNBENCHMARKED until measured.

## Future implementation ordering

M1: Gateway contracts, router, deterministic-first intent classification.
M2: Capability registry, model routing, scoring, tie-breaking.
M3: Credential store, quota manager, free-tier enforcement.
M4: Provider resilience, circuit breaker, failover, retry.
M5: Context manager, token optimization, caching.
M6: Structured output validator, tool-call permission, response validation.
M7: Local inference admission, multi-agent boundaries.
M8: Research intelligence, medical intelligence contracts.
M9: AI security controls, observability, dashboard.
M10: Execution scenario validation against prototypes.

No milestone starts automatically. Owner authorization required before implementation.
