# Future implementation contract

**Status: PROPOSED; implementation NOT AUTHORIZED.** This contract removes fundamental ambiguity for a future coding phase. Names and signatures are illustrative Rust-like pseudocode, not compiled source or final dependency choices. Detailed behavior lives in the linked Phase 02 contracts.

## Modules and ownership

| Proposed module | Owns | Depends on |
|---|---|---|
| `core::bootstrap` | Validated startup/shutdown | config, store, registry, supervisor |
| `core::events` | Typed envelopes and bounded routing | shared types, journal abstraction |
| `core::tasks` | Task/attempt state and dispatch | events, policy, resources, store |
| `core::policy` | Deterministic authorization receipts | identity, config |
| `core::resources` | Reservations and pressure transitions | metrics, config |
| `core::ipc` | Local protocol framing and identity | policy, shared types |
| `core::store` | Atomic journal and recovery queries | storage adapter |
| `core::supervisor` | Owned children and cancellation | tasks, resources |

Capability adapters depend inward on typed Core contracts. Core must not import provider, connector, browser or voice implementations. Mitra Tasks owns schedule semantics while Core owns execution lifecycle. Mitra System owns Windows actions after policy approval. See [registry](SUBSYSTEM_REGISTRY.md) and [dependency rules](../DEPENDENCY_RULES.md).

```rust
// Illustrative signatures only; not executable or selected APIs.
trait Capability {
    fn descriptor(&self) -> CapabilityDescriptor;
    async fn execute(&self, ctx: ExecutionContext, input: TypedInput) -> Result<Outcome, RuntimeError>;
}
trait AuthorizationGate {
    fn decide(&self, identity: ClientIdentity, action: ActionScope) -> Decision;
}
trait TaskJournal {
    fn compare_and_commit(&self, id: TaskId, expected_version: u64, transition: Transition) -> Result<u64, StoreError>;
    fn pending_recovery(&self) -> Result<Vec<RecoveryCandidate>, StoreError>;
}
trait ResourceManager {
    fn reserve(&self, estimate: ResourceEstimate, deadline: Deadline) -> Result<Lease, CapacityError>;
}
```

`ExecutionContext` contains task/attempt/correlation IDs, immutable authorization receipt reference, deadline, cancellation scope, resource lease and sanitized provenance; no raw secret. `EventEnvelope` includes version, stable message ID, class, correlation/causation, origin, priority, TTL and bounded typed payload. `TaskEnvelope` includes the fields in [orchestration](TASK_ORCHESTRATION.md). Schema migrations must be versioned; incompatible messages fail closed.

## Nonnegotiable contracts

1. Commit effect intent before dispatch; use a stable effect key. Unknown external outcome goes to `RecoveryRequired` and never blindly replays.
2. Lifecycle transitions compare expected task version and attempt generation. Terminal tasks never reopen; retry allocates a new attempt.
3. All work has an owner, deadline, finite retry budget, bounded mailbox and cancellation scope. Stop uses a reserved control lane.
4. The independent gate checks action, target, identity and expiry at the effect boundary. Model output cannot create approval.
5. Cross-process messages are framed, authenticated, versioned, byte-bounded and fail closed. Helper commands are allowlisted.
6. Core remains responsive under worker crash and 4 GB pressure. Numeric targets are **UNBENCHMARKED** until measured.
7. Sensitive payloads and credentials do not enter task/event envelopes, traces or Graphify indexing.

## Future implementation sequence and evidence

| Milestone | Depends on | Required tests/benchmarks before acceptance |
|---|---|---|
| M1 typed schemas, config and gate contracts | Owner authorization | Schema/version, config precedence, denial and redaction tests |
| M2 durable journal and lifecycle | M1 | Transition matrix, crash injection, migration/restore |
| M3 bounded event router and supervision | M2 | Saturation, ordering, child failure, stop under pressure |
| M4 local IPC and session identity | M1–M3 | Multi-user, pipe squatting, malformed frame and reconnect |
| M5 deterministic local workers | M1–M4 | Offline command, cancellation, process tree, 4 GB benchmark |
| M6 optional connector/AI workers | M1–M5 | Quota, privacy, idempotency, uncertain external action |

No milestone starts automatically. Tokio, SQLite, named pipes, DPAPI and Job Objects remain proposed choices pending security, license, dependency and resource review. The [traceability matrix](../../requirements/PHASE_02_TRACEABILITY.md) defines requirement IDs and future verification. Open decisions include service need, precise caps, retention, backup, executor selection and cross-session behavior.
