# Crash Recovery Audit — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Source inspected

`crates/mitra-core/src/recovery.rs` — `TaskStore::recover`, `list_recovery_required`, `recovery_flag`. Also `persistence.rs` for `transition_internal` recovery flag handling.

## Recovery rules

| State at crash | Recovery action | Result | Flag |
|---|---|---|---|
| `Running` | Mark for recovery | `RecoveryRequired` | `recovery_required = 1` |
| `Cancelling` | Mark for recovery | `RecoveryRequired` | `recovery_required = 1` |
| `Waiting` | Mark as failed | `Failed` | `recovery_required = 1` |
| All others | Untouched | unchanged | unchanged |

Reasons (set in `recovery_reason` column):
- Running: `"crash recovery: execution in-flight at crash"`
- Cancelling: `"crash recovery: cancellation effect uncertain at crash"`
- Waiting: `"crash recovery: interrupted while waiting"`

## Invariants verified by source inspection

### 1. Deterministic
The match on state is exhaustive and order-independent. Same input state always produces the same output state and reason string. Verified.

### 2. Idempotent
After `recover()`, in-flight tasks are moved out of `Running`/`Cancelling`/`Waiting` into `RecoveryRequired`/`Failed`. A second `recover()` call finds no tasks in the in-flight states and returns an empty `Vec`. Verified by test `recover_is_idempotent` (checks journal length unchanged after second pass).

### 3. Terminal states remain terminal
`RecoveryRequired`, `Cancelled`, `Succeeded`, `Failed`, `TimedOut`, `Expired` are not in the match arms that modify state. The `_ => continue` arm skips them. Verified by test `recover_leaves_terminal_states_alone`.

### 4. Cancellation intent survives restart
`Cancelling` tasks transition to `RecoveryRequired` with reason "cancellation effect uncertain". The `recovery_required` flag is set to 1. The flag is cleared when the task is acted upon (transition out of `RecoveryRequired` sets `recovery_required = 0`). Verified by test `recover_marks_in_flight_tasks` (task 2, `Cancelling` → `RecoveryRequired`).

### 5. Interrupted tasks are not silently marked successful
`Running` tasks move to `RecoveryRequired`, never `Succeeded`. Verified by source and tests.

### 6. Interrupted tasks are not automatically replayed
`recover()` only transitions states; it does not re-execute any task logic. There is no replay mechanism. `RecoveryRequired` tasks must be acted upon manually (e.g., `transition` to `Queued`).

### 7. Repeated recovery does not corrupt state
The `WHERE ?1 = 1` clause selects all tasks; in-flight states are filtered in Rust. After recovery, those tasks are no longer in-flight, so a second call is a no-op. Verified by test `recover_is_idempotent`.

### 8. Recovery errors are surfaced
`recover()` returns `MitraResult<Vec<RecoveryRecord>>`. Unknown state strings in the `tasks` table return `MitraError::Lifecycle`. SQL errors return `MitraError::Io`. Verified by source.

### 9. Partial recovery does not leave inconsistent records
All updates run inside a single `BEGIN IMMEDIATE` transaction. If any UPDATE or INSERT fails, the entire transaction rolls back. Verified by source structure.

### 10. Concurrent recovery attempts
Not tested. `recover()` uses `BEGIN IMMEDIATE`, which serializes writers. Two concurrent `recover()` calls would serialize: the second would see the first's already-recovered states and be a no-op. This is safe by transaction semantics but not verified by an adversarial test. **Limitation: concurrent recovery not tested.**

## States not covered

The recovery rules cover `Running`, `Cancelling`, and `Waiting`. Other non-terminal states that could be in-flight at crash:

| State | Recovery handling | Notes |
|---|---|---|
| `Created` | Untouched | Task was never started; safe to leave |
| `Validating` | Untouched | Pre-execution; safe to leave |
| `AwaitingAuthorization` | Untouched | Pre-execution; safe to leave |
| `Scheduled` | Untouched | Pre-execution; safe to leave |
| `Queued` | Untouched | Pre-execution; safe to leave |
| `Admitted` | Untouched | Pre-execution; safe to leave |
| `RetryScheduled` | Untouched | Pre-execution; safe to leave |
| `RecoveryRequired` | Untouched | Already flagged; idempotent landing state |

**Observation:** `RecoverRequired` is not a terminal state (it can transition to `Queued`, `Succeeded`, `Failed`, or `Cancelling`). A recovered task sitting in `RecoveryRequired` is not "resolved" until operator intervention. This is by design.

## Crash simulation limitations

A true crash test (child process killed at a controlled checkpoint, then parent re-opens the DB and runs recovery) was NOT performed. The available tests simulate crash by creating tasks in in-flight states via the API, then calling `recover()`. This verifies recovery logic but does NOT verify:
- WAL file consistency after `SIGKILL` / `TerminateProcess`
- Transaction atomicity under abrupt termination mid-transaction
- `task_journal` integrity after crash

**Finding LOW-02:** No subprocess crash-simulation test exists. Recovery is verified logically (state → state mapping) but not at the OS/process level.

## Version and generation handling

`recover()` bumps `version` by 1 but preserves `generation`:
```rust
let new_version = StateVersion(version + 1);
let new_generation = AttemptGeneration(generation);
```
This is correct: recovery is not a new attempt, so generation is unchanged. No generation increment occurs on recovery.

## Tests

| Test | Verifies |
|---|---|
| `recover_marks_in_flight_tasks` | Running/Cancelling/Waiting → RecoveryRequired/Failed; Created/Succeeded untouched |
| `recover_is_idempotent` | Second pass returns empty; journal length unchanged |
| `recover_leaves_terminal_states_alone` | Succeeded task unchanged |
| `recovery_flag_cleared_when_acted_on` | Transition out of RecoveryRequired clears flag |
| `recovery_required_list_empty_when_none` | `list_recovery_required` empty when no tasks flagged |

## Verdict

**Crash recovery: PARTIAL.** Logical recovery rules are deterministic, idempotent, and correctly handle terminal states. Subprocess-level crash testing and concurrent recovery testing were not performed.
