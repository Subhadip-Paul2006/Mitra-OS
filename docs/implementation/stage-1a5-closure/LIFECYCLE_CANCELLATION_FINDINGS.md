# Task Lifecycle and Cancellation Findings

Components: `crates/mitra-core/src/lifecycle.rs`, `crates/mitra-core/src/cancellation.rs`

## LC-01: Terminal-state protection (verified PASS)

- **Evidence**: `TaskState::is_terminal()` returns true for Cancelled, Succeeded, Failed, TimedOut, Expired. `transition()` rejects any transition out of a terminal state with `MitraError::Lifecycle`. `allowed_transitions()` returns `&[]` for all terminal states.
- **Test**: `terminal_state_protected` (passes). Verifies no transition out of Succeeded and journal length preserved.
- **Severity**: None (design property, verified).

## LC-02: CAS prevents stale transitions (verified PASS)

- **Evidence**: `transition_cas()` compares `self.version == expected_version && self.generation == expected_generation` before delegating to `transition()`. Stale CAS is rejected with `MitraError::Lifecycle`.
- **Test**: `cas_stale_rejected` (passes). Verifies stale version/generation rejected, current CAS succeeds.
- **Severity**: None (design property, verified).

## LC-03: Version monotonicity (verified PASS)

- **Evidence**: `transition()` increments `self.version` by 1 on every successful transition via `saturating_add(1)`. Generation increments only on entry to Running.
- **Test**: `full_valid_path_advances_version` (passes). Verifies version advances from 1 to 5 across Created→Validating→Queued→Running→Succeeded; generation advances from 1 to 2 on Running entry.
- **Severity**: None (design property, verified).

## LC-04: Idempotent cancellation request (verified PASS)

- **Evidence**: `request_cancellation()` returns `CancellationOutcome::AlreadyCancelling` if already in Cancelling state, without adding a journal entry. First request transitions to Cancelling and adds one journal entry.
- **Test**: `cancellation_request_idempotent` (passes).
- **Severity**: None (design property, verified).

## LC-05: Cancellation on terminal state rejected (verified PASS)

- **Evidence**: `request_cancellation()` checks `self.state.is_terminal()` first and returns `MitraError::Lifecycle` ("cannot cancel a terminal task").
- **Test**: `cancellation_on_terminal_rejected` (passes).
- **Severity**: None (design property, verified).

## LC-06: Cancellation acknowledgment requires Cancelling state (verified PASS)

- **Evidence**: `acknowledge_cancellation()` returns `MitraError::Lifecycle` ("task is not in the Cancelling state") if `self.state != TaskState::Cancelling`. Transitions to Cancelled (certain) or RecoveryRequired (uncertain).
- **Test**: `acknowledge_cancellation_certain_and_uncertain` (passes).
- **Severity**: None (design property, verified).

## LC-07: Concurrent cancellation request convergence (verified PASS)

- **Evidence**: `CancellationToken::request()` uses `compare_exchange_weak` loop; concurrent requests converge to REQUESTED exactly once.
- **Test**: `concurrent_requests_converge` (8 threads, passes), `concurrent_request_and_confirm_converge` (8 threads, passes).
- **Severity**: None (design property, verified).

## LC-08: No resurrection after confirmation (verified PASS)

- **Evidence**: `CancellationToken::request()` returns `false` if state is CONFIRMED. `confirm()` returns `false` if already CONFIRMED. No path from CONFIRMED back to IDLE or REQUESTED.
- **Test**: `no_resurrection_after_confirmation` (passes).
- **Severity**: None (design property, verified).

## LC-09: Cancellation is advisory only — no enforcement (FINDING)

- **Evidence**: `CancellationToken` is a standalone `AtomicU8` state machine. No worker, executor, or task runner consults `is_cancelled()` to stop execution. The lifecycle `Task` states Cancelling/Cancelled/RecoveryRequired exist, but nothing actually terminates a Running task. The token state and task lifecycle state are decoupled — a task can be in Running while its token is Confirmed.
- **Impact**: A stuck or malicious task can ignore cancellation and run indefinitely. There is no bounded response time for cancellation.
- **Preconditions**: Any long-running task that does not poll `CancellationToken::is_cancelled()`.
- **Remediation**: Introduce an execution boundary (worker/executor) that polls cancellation and transitions the task lifecycle accordingly, with bounded stop deadline.
- **Severity**: MEDIUM — No cancellation enforcement exists at any execution boundary.
- **Classification**: B (missing enforcement required before privileged functionality).

## LC-10: TaskTable is in-memory only — no crash recovery (FINDING)

- **Evidence**: `TaskTable` uses `HashMap<TaskId, Task>` in memory. No persistence, no WAL, no SQLite, no crash recovery. `TaskTable` documentation explicitly states "Non-durable in-memory table of tasks by id. Intended for tests and the synthetic CLI demo; no persistence is part of Stage 1A."
- **Impact**: All task state is lost on process restart or crash. No task can survive a restart.
- **Remediation**: Implement durable task persistence (SQLite per Phase 04 contract) with crash recovery.
- **Severity**: MEDIUM — Critical for any production use, but explicitly deferred by design in Stage 1A.
- **Classification**: C (feature intentionally deferred to Stage 1B).

## LC-11: No scheduler for Scheduled/Queued/Admitted states (FINDING)

- **Evidence**: The transition table defines `Scheduled → Queued → Admitted → Running` but no scheduler service exists to drive these transitions. `TaskTable::transition()` can move a task through these states manually, but nothing automatically admits queued tasks based on capacity (`max_concurrent_tasks`).
- **Impact**: `max_concurrent_tasks` config bound (1–1024) is declared but never enforced. Tasks cannot be queued and admitted by a scheduler.
- **Remediation**: Implement a scheduler service that enforces concurrency bounds and drives tasks through Scheduled→Queued→Admitted→Running.
- **Severity**: MEDIUM — Concurrency bound is unenforced.
- **Classification**: C (feature intentionally deferred to Stage 1B).

## LC-12: Cancellation from Created state transitions directly to Cancelling

- **Evidence**: `allowed_transitions(Created)` includes `Cancelling`. `request_cancellation()` on a Created task transitions it directly to Cancelling, bypassing Validating/AwaitingAuthorization/Scheduled/Queued/Admitted/Running.
- **Impact**: This is by design — cancellation is orthogonal to task state. However, it means a task can be cancelled before it has been admitted or started, which may be surprising.
- **Severity**: INFO — Design decision, documented in tests (`cancellation_before_task_start`).
- **Classification**: D (future-stage hardening recommendation — clarify cancellation-before-admission semantics).

## LC-13: Cancellation token state and task lifecycle state are decoupled

- **Evidence**: `CancellationToken` (in `cancellation.rs`) and `TaskState` (in `lifecycle.rs`) are separate concepts with no linkage. A task's `Cancelling` state does not set any `CancellationToken`, and a `CancellationToken`'s `Confirmed` state does not affect any task.
- **Impact**: No coordination between token-based cancellation and lifecycle-based cancellation.
- **Severity**: LOW — Design gap, not a defect.
- **Classification**: D.

## Summary

| Finding | Severity | Classification |
|---------|----------|----------------|
| LC-09: Cancellation advisory only, no enforcement | MEDIUM | B |
| LC-10: TaskTable in-memory, no crash recovery | MEDIUM | C |
| LC-11: No scheduler for Queued/Scheduled/Admitted | MEDIUM | C |
| LC-12: Cancellation from Created state | INFO | D |
| LC-13: Token state and lifecycle state decoupled | LOW | D |

**Task lifecycle: PARTIAL** — State machine, CAS, and terminal-state invariants are correct, but cancellation is advisory and no scheduler or persistence exists.

**Cancellation: PARTIAL** — Race-safe, idempotent, no-resurrection token design is correct, but purely advisory with no enforcement boundary.