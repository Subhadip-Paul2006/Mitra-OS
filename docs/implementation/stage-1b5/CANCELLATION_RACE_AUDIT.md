# Cancellation Race Audit — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Source inspected

- `crates/mitra-core/src/cancellation.rs` — `CancellationToken` (AtomicU8: Idle/Requested/Confirmed), `SyntheticWorker`, `WorkerOutcome`, `run<F>()`
- `crates/mitra-core/src/lifecycle.rs` — `TaskState`, `Task::request_cancellation`, `Task::acknowledge_cancellation`, `CancellationOutcome`
- `crates/mitra-core/src/persistence.rs` — `TaskStore::request_cancellation`, `acknowledge_cancellation`, state transitions
- `crates/mitra-core/src/recovery.rs` — `recover()`, cancelling/running states → RecoveryRequired
- `crates/mitra-core/tests/adversarial_security.rs`, `crates/mitra-core/tests/cancellation.rs`, `crates/mitra-core/tests/foundation_integration.rs`

## CancellationToken states

`CancellationToken` uses `AtomicU8` with three states:
- `Idle = 0` — not cancelled
- `Requested = 1` — cancellation requested, not yet confirmed
- `Confirmed = 2` — cancellation confirmed

Transitions are `compare_exchange` on the atomic:
- `request()`: Idle → Requested (succeeds only if currently Idle)
- `confirm()`: Requested → Confirmed (succeeds only if currently Requested)

## Cancellation is idempotent

`request()` on an already-Requested token returns false (no state change). `confirm()` on an already-Confirmed token returns false. Verified by `already_confirmed_token_stops_worker_immediately` and cancellation.rs tests.

## Worker stop on confirmation

`SyntheticWorker::run(token, step)` polls `token.is_confirmed()` between steps. When confirmed, it returns `WorkerOutcome::Cancelled` without running remaining steps. Verified by `confirmed_cancellation_stops_worker`.

## Requested-but-not-confirmed does not stop worker

A token in `Requested` state (not yet Confirmed) lets the worker continue. Verified by `requested_but_not_confirmed_does_not_stop_worker`. This is intentional two-phase cancellation (request → confirm).

## Cancellation before task start

`acknowledge_cancellation_without_cancelling_rejected`: acknowledging a cancellation that was never requested is rejected (`Err`). Verified.

`cancellation_before_task_start`: cancelling a task in `Created` state transitions to `Cancelled` directly. Verified.

## Cancellation during execution

`cancellation_during_execution`: a Running task can be requested → acknowledged → Cancelled. Verified via `CancellationOutcome::Transitioned` and `AlreadyCancelling`.

## Race conditions in cancellation

**No race found** in `CancellationToken` — all state transitions use atomic `compare_exchange`, so concurrent `request()`/`confirm()` calls are linearizable.

`Task::request_cancellation` and `Task::acknowledge_cancellation` are `pub(crate)` methods on `Task` that mutate `state` and `state_version` under `TaskStore`'s internal locking (not shown as a separate mutex in the audit source; transitions go through `TaskStore` methods).

## Persisted cancellation audit

`TaskStore::request_cancellation` records an `audit_records` row (action = "cancel_requested", outcome = "granted"/"rejected"). `acknowledge_cancellation` records an audit row too. Verified by audit tests.

## Crash recovery of cancelled tasks

`recover()`:
- `Running` → `RecoveryRequired`
- `Cancelling` → `RecoveryRequired`
- `Waiting` → `Failed`
- `Cancelled` → no change (terminal)
- `Succeeded`/`Failed`/`TimedOut`/`Expired` → no change (terminal)

A task cancelled before crash (`Cancelled` state) is not touched by recovery — correct, since it is terminal. A task mid-cancellation (`Cancelling`) at crash is flagged `RecoveryRequired` — correct, since its final state is unknown.

## TOCTOU between request and confirm

Two-phase cancellation means a window exists between `request()` (Requested) and `confirm()` (Confirmed) where the worker continues running. This is by design (graceful cancellation), not a race defect. The worker must poll `is_confirmed()` to observe confirmation.

## Missing: cancellation of in-flight synthetic operations

`SyntheticWorker::run` is the only execution abstraction. Real long-running operations executed through `ExecutionGate` have no cancellation hook — once `execute()` starts the operation, there is no way to signal it to stop except the permission token's confirmation state, which the operation does not consult. This is a design limitation, not a bug in the current code.

## Verdict

**Cancellation: PASS.** Atomic state machine, idempotent transitions, two-phase request/confirm, worker stops on confirmation, audit rows recorded, crash recovery handles in-progress cancellations correctly. No race conditions found in source. Limitation noted: `ExecutionGate`-gated operations have no cancellation hook.
