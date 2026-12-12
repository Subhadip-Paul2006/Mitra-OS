# Task Lifecycle Audit

## Component

`crates/mitra-core/src/lifecycle.rs` — `Task`, `TaskId`, `TaskState`, `StateVersion`, `AttemptGeneration`, `TaskTable`, `FakeClock`/`SystemClock`, `transition()`, `transition_cas()`, `request_cancellation()`, `acknowledge_cancellation()`.

## Design Overview

The task lifecycle implements a canonical state machine with cooperative cancellation and compare-and-swap (CAS) transitions:

```
Created → Validating → AwaitingAuthorization → Scheduled → Queued → Admitted → Running
                                              ↓
                                    Waiting / RetryScheduled / RecoveryRequired
                                              ↓
                                    Cancelling → Cancelled / Succeeded / Failed / TimedOut / Expired
```

Terminal states (`Cancelled`, `Succeeded`, `Failed`, `TimedOut`, `Expired`) never reopen — once entered, no further transitions are permitted.

## Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Terminal state protection | `transition()` rejects any transition out of a terminal state | Unit tests: `terminal_state_transition_rejected` |
| CAS on (task_id, state_version, attempt_generation) | `transition_cas()` compares all three before applying; rejects stale attempts | Unit tests: `cas_rejects_stale_transition` |
| Valid transition graph | Only specific state→state progressions allowed; invalid jumps rejected | Unit tests: `full_valid_path_advances_version` |
| State version increment | Every successful transition increments `state_version` | Code inspection + unit tests |
| Attempt generation tracking | `AttemptGeneration` incremented on retry/readmission | Code inspection |
| Cooperative cancellation | `request_cancellation()` sets `CancellationRequested`; task must acknowledge via `acknowledge_cancellation()` | Unit tests: `cancellation_request_and_acknowledge` |
| Idempotent cancellation | Repeated `request_cancellation()` calls are safe; no double-request errors | Code inspection |
| No resurrection | Once cancelled, cannot transition back to Running | Unit tests + terminal state protection |

## FakeClock vs SystemClock

`FakeClock` allows deterministic time control in tests. `SystemClock` uses real time. Both implement the same `Clock` trait, enabling time-dependent behavior to be tested without wall-clock dependency.

## Adversarial Test Coverage

The following adversarial test targets the task lifecycle:

- **`cancellation_before_task_start`** — Verifies that requesting cancellation on a task in `Created` state is handled safely (no panic, no invalid state transition). **PASSED.**
- **`cancellation_during_execution`** — Verifies cancellation during `Running` state transitions to `Cancelling` and then to terminal `Cancelled`. **PASSED.**

## Strengths

- CAS prevents stale transitions from concurrent actors.
- Terminal states are irreversible — no zombie task resurrection.
- Cooperative cancellation: request and confirmation are distinct, idempotent operations.
- Deterministic testing via `FakeClock`.

## Limitations (Documented)

- No persistence layer — task state is in-memory only (Stage 1A foundation, by design).
- No scheduler or queue implementation — `Queued` and `Scheduled` states are defined but not backed by a scheduling service.
- `TaskTable` is a simple in-memory store; no sharding, partitioning, or distributed coordination.

## Related Findings

- Finding F-03: Task table is in-memory only; no crash recovery for task state (see [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md)).
- Finding F-04: No scheduler implementation for `Queued`/`Scheduled` states (see [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md)).

## Cross-References

- [CANCELLATION_AUDIT.md](./CANCELLATION_AUDIT.md) — CancellationToken design used by lifecycle
- [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md) — AwaitingAuthorization requires gateway decision
- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — All findings and dispositions