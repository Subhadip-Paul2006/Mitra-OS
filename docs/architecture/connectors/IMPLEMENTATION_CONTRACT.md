# Implementation Contract

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define the future implementation contract for Mitra Connect: proposed Rust module boundaries, illustrative connector traits, manifest contracts, capability discovery, authentication interfaces, permission enforcement, MCP transport abstraction, native/REST/browser adapters, synchronization contracts, offline mutation queue contracts, conflict resolution contracts, connector event contracts, cancellation, error classifications, resource admission, security invariants, privacy invariants, required future tests, required future benchmarks, and implementation ordering. Code examples are inside Markdown only; no interfaces are implemented.

## Proposed Rust module boundaries

```
mitra-connect/
  connector_manager.rs    # central orchestration
  registry.rs             # connector registry, manifests
  lifecycle.rs            # connector lifecycle states
  capability.rs           # capability discovery
  permission_gateway.rs   # authorization enforcement
  oauth_manager.rs        # OAuth 2.0 + PKCE flows
  credential_broker.rs    # secure token storage/retrieval
  mcp_client.rs           # MCP client (transport abstraction)
  native_adapter.rs       # Windows native application adapter
  rest_adapter.rs         # REST API adapter
  browser_adapter.rs      # browser automation adapter (Phase 07)
  sync_engine.rs          # incremental/full sync
  mutation_queue.rs       # offline mutation queue
  cache.rs                # offline cache with TTL
  conflict_resolver.rs    # conflict detection/resolution
  event_adapter.rs        # connector events to Mitra Tasks
  rate_limit.rs           # rate limit manager
  error_recovery.rs       # error classification, retry, backoff
  observability.rs        # connector observability (no credentials)
```

## Illustrative connector traits

```rust
/// Every connector declares its manifest and capabilities.
pub trait Connector {
    fn manifest(&self) -> &ConnectorManifest;
    fn capabilities(&self) -> Vec<Capability>;
    fn health_check(&self) -> HealthResult;
}

/// Lifecycle: install, enable, disable, disconnect, revoke, uninstall.
pub trait ConnectorLifecycle {
    fn enable(&self) -> LifecycleResult;
    fn disable(&self) -> LifecycleResult;
    fn disconnect(&self) -> LifecycleResult;
    fn revoke(&self) -> LifecycleResult;
    fn uninstall(&self) -> LifecycleResult;
}

/// Authentication interface for OAuth/token connectors.
pub trait Authenticator {
    fn authorize(&self, scopes: &[Scope]) -> AuthResult;
    fn refresh(&self) -> AuthResult;
    fn revoke(&self) -> AuthResult;
}

/// Permission enforcement for every external action.
pub trait PermissionGateway {
    fn check_read(&self, connector: &str, scope: &Scope) -> PermissionResult;
    fn check_write(&self, connector: &str, scope: &Scope) -> PermissionResult;
    fn require_approval(&self, action: &HighImpactAction) -> ApprovalResult;
}

/// Sync contract: incremental/full sync, offline mutations, conflict resolution.
pub trait SyncEngine {
    fn sync_incremental(&self, connector: &str) -> SyncResult;
    fn queue_mutation(&self, mutation: Mutation) -> QueueResult;
    fn resolve_conflict(&self, conflict: Conflict) -> Resolution;
}

/// MCP transport abstraction.
pub trait McpTransport {
    fn initialize(&self) -> McpResult;
    fn list_tools(&self) -> McpResult;
    fn call_tool(&self, name: &str, args: Value) -> McpResult;
    fn close(&self) -> McpResult;
}
```

## Connector manifest contract

- Manifest parsed and validated at registration (schema in CONNECTOR_MANIFESTS.md).
- `connector_id` unique within registry; reverse-domain pattern.
- `connector_type` one of: native, rest_api, mcp, browser_based, event_driven, file_based.
- `data_sensitivity` maps to a memory domain (restricted for medical/credential).
- `resource_limits` bounded per profile; validated at admission.
- Manifest integrity verification (signed/hash) — future implementation.

## Capability discovery

- Registry exposes manifests to Mitra Core and management UX.
- Duplicate `connector_id` detection.
- Trust classification: trusted / restricted / untrusted.
- Enabled / disabled / disconnected / revoked / deprecated states.

## Authentication interfaces

- OAuth 2.0 authorization code with PKCE (public client).
- Local callback with state validation and redirect URI exact match.
- Refresh token rotation where supported; revocation clears local tokens.
- Scope minimization: only scopes needed for connector capabilities.

## Permission enforcement

- Read permission does not imply write permission.
- High-impact actions require explicit user approval.
- Revocation stops future access; cached credentials cleared.
- Credentials never in logs or AI prompts.

## MCP transport abstraction

- Supported transports: stdio (local), HTTP/SSE (remote, evaluated).
- stdio preferred for local servers; HTTP/SSE only for configured remote servers.
- Capability negotiation during initialize.
- Tool allowlist enforced by permission gateway; result validated (schema + size).
- Timeouts and cancellation on every invocation.
- Audit logging of tool invocations (credentials excluded).

## Native application adapter

- Windows process launch (e.g. Notepad) via `std::process::Command`.
- File system APIs for .txt/.md notes; file locking; atomic writes.
- UI Automation only when justified; not default.
- File traversal and reparse-point guards.

## REST adapter

- HTTP client with connection pooling, timeouts, retries, result validation.
- Network allowlist; SSRF protections.

## Browser adapter

- Deferred to Phase 07; existing Chrome/Edge sessions, isolated profiles, no credential extraction, explicit approval before actions, no CAPTCHA/MFA bypass.

## Synchronization contracts

- Read-through caching with TTL freshness and retention.
- Incremental sync with sync tokens; full resynchronization on corruption.
- Offline mutation queue with operation IDs (idempotency).
- Tombstones for deletions; sync checkpoints.
- Network restoration auto-resumes pending sync.
- Partial failure recovery: per-record success/failure.

## Offline mutation queue contracts

- Operation ID per mutation; deduplication on replay.
- Queue depth bounded per profile.
- Pending mutations survive connector disable; cleared on revocation/uninstall.

## Conflict resolution contracts

- Conflict detection via ETags, sync tokens, revision tokens, timestamps.
- Field-level merge for non-overlapping fields; user resolution for conflicts.
- Last-write-wins NOT used blindly for consequential records.
- Authoritative system defined per data category.

## Connector event contracts

- Event identity (event_id), deduplication, at-least-once delivery.
- Permission checks before action; quiet hours; notification priority.
- Cancellation and audit records (credentials excluded).
- No unrestricted autonomous cross-application actions (Phase 08).

## Cancellation

- Every request supports cancellation; long-running operations cancellable.
- Cancellation propagates through adapter, sync engine, MCP client.

## Error classifications

Transient / Auth / Permission / NotFound / RateLimit / Permanent / Isolation.
- Transient: retry with bounded backoff.
- Auth: refresh; re-auth if needed.
- Permission: surface to user; no retry.
- Permanent: surface; manifest review.

## Resource admission

- Lazy activation; no MCP server auto-started at login.
- Per-profile bounds on connector processes, MCP servers, cache, sync concurrency.
- Browser automation not allowed on Ultra Lite (4 GB).
- All resource estimates UNBENCHMARKED.

## Security invariants

1. Every external action passes through the permission gateway.
2. Read and write permissions separate.
3. High-impact actions require explicit approval.
4. Credentials never in logs or AI prompts.
5. Revocation stops future access (cached credentials cleared).
6. External content treated as untrusted.
7. Connector failures cannot crash Mitra Core.
8. Timeouts, cancellation, bounded retries on all requests.
9. Rate limits and free-tier restrictions respected.
10. No unauthorized paid service calls.

## Privacy invariants

1. Connector data separated by user, account, and permission scope.
2. Sensitive information does not automatically enter general memory.
3. Connector access does not imply indefinite retention.
4. Source provenance recorded for retained data.
5. Revocation triggers cache clearing and deletion propagation.

## Required future tests

- Connector enable/disable without affecting Core.
- Authorization denial; read/write separation; approval gate.
- Credential leakage (no credentials in logs/prompts).
- Revocation; disconnect; uninstall (cache + credentials cleared).
- Offline write queued and synced on restore; cache TTL eviction.
- Untrusted content sanitized; connector crash contained (Core survives).
- Timeout and bounded retry; rate-limit backoff; no unauthorized paid call.
- Cross-account isolation; sensitive data to restricted memory.
- PKCE flow; state validation; refresh rotation; token revocation.
- Calendar CRUD with approval; offline event + sync; incremental sync; conflict resolution.
- Notepad open/read/write; note-to-reminder on confirmation.
- Maps URL with consent; YouTube search; Gmail read/send; Drive search.
- Idempotent mutation replay; conflict detection/resolution.
- MCP connect/discovery/tool call; untrusted server restriction; timeout/cancellation.
- Resource profile fit; lazy activation; bounded sync concurrency.

## Required future benchmarks

- Connector activation latency.
- Sync throughput and latency per profile.
- Cache hit ratio and memory usage per connector.
- MCP subprocess overhead per server.
- Browser automation overhead (Phase 07).
- All benchmarks UNBENCHMARKED; target-device (4 GB) validation required.

## Implementation ordering (M1–M8)

- M1: Connector framework (manager, registry, lifecycle, capability discovery).
- M2: Authorization gateway (permission enforcement, read/write separation, approval).
- M3: Credential broker + OAuth manager (PKCE, secure storage, refresh, revocation).
- M4: Connector lifecycle (enable/disable/disconnect/revoke/uninstall journeys).
- M5: Sync engine (read-through cache, incremental sync, mutation queue, conflict resolution).
- M6: Error recovery (classification, retry, backoff, cancellation).
- M7: Rate-limit manager.
- M8: Memory integration + connector events (restricted memory, event adapter).
- M9–M15: Individual connectors (Calendar, Notes, Maps, YouTube, Gmail, Drive, GitHub/Slack/Telegram).
- M16: Browser adapter (Phase 07).

## Documentation-only boundary

No Rust code, traits, modules, or implementations exist. All examples are illustrative sketches inside Markdown only.
