# Permission Enforcement — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## Purpose

Documents how the permission enforcement boundary works in Stage 1B: the `ExecutionGate` wraps the `PermissionGateway` and only allows operations to execute when a valid `Decision::Allowed` is held. Enforcement is fail-closed — any absence of a valid decision denies execution.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                   ExecutionGate<P>                      │
│  ┌───────────────────────────────────────────────────┐   │
│  │  execute(op)                                       │   │
│  │  ├─ gateway.decide(ctx) → Decision                 │   │
│  │  ├─ Decision::Allowed  → run op, return Executed   │   │
│  │  ├─ Decision::Denied   → return NotPermitted       │   │
│  │  └─ error              → propagate, op not run     │   │
│  └───────────────────────────────────────────────────┘   │
│           ▲                      ▲                       │
│           │                      │                       │
│  PermissionPolicy bound  PermissionGateway<P>           │
│  (marker trait)          (decide, revoke, receipt)      │
└─────────────────────────────────────────────────────────┘
```

## Key properties

| Property | Implementation | Status |
|---|---|---|
| Fail-closed, deny by default | `ExecutionGate::execute()` only runs on `Decision::Allowed`; any other decision (or error) denies. | Implemented |
| No self-authorization | The model/LLM has no role in `PermissionGateway`; `ApprovalPolicy` (test-only) is the only policy that can approve, and it is not used in production. | Implemented |
| Revocation-aware | `PermissionGateway::revoke()` propagates lock poison as `MitraError::Permission`; `decide()` propagates `is_revoked()?` errors, so an unavailable revocation store denies. | Implemented |
| Auditable decision metadata | Every `Decision` carries a `Receipt` (id, action, scope, actor, outcome, timestamp, revoked flag). | Implemented |
| No bypass flag | No bypass mechanism exists in `ExecutionGate` or `PermissionGateway`. | Implemented |
| Typed errors | All errors propagate as `MitraError`; no `unwrap`/`expect` in production code (workspace lints deny both). | Implemented |

## Interface

```rust
pub struct ExecutionGate<P: PermissionPolicy> {
    gateway: PermissionGateway<P>,
}

impl<P: PermissionPolicy> ExecutionGate<P> {
    pub fn new(gateway: PermissionGateway<P>) -> Self
    pub fn gateway(&self) -> &PermissionGateway<P>
    pub fn execute<F, R>(&self, op: F) -> MitraResult<GateOutcome<R>>
    where F: FnOnce() -> MitraResult<R>
}

pub enum GateOutcome<R> {
    Executed { value: R, receipt_id: ReceiptId },
    NotPermitted { receipt_id: ReceiptId },
}
```

## Test-only policy

`ApprovalPolicy` lives only in the `#[cfg(test)]` module of `execution.rs`. It allows only `(action, scope)` pairs that have been pre-registered via `approve(action, scope)`. It is not compiled into production builds.

## Tests

| Test | Verifies |
|---|---|
| `allowed_operation_runs_once` | `Decision::Allowed` runs the operation exactly once |
| `approval_required_blocks_execution` | Without approval, `execute()` returns `NotPermitted` and op is not run |
| `denied_operation_is_not_run` | `Decision::Denied` prevents operation execution |
| `revoked_consent_blocks_execution` | After revocation, subsequent `execute()` calls return `NotPermitted` |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[TEST_REPORT]], [[AUDIT_PERSISTENCE]]
