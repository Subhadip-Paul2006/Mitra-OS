# Recovery Contract — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## Purpose

Defines the crash recovery contract for the Stage 1B durable persistence layer. Recovery is deterministic, idempotent, and runs inside a single `BEGIN IMMEDIATE` transaction to serialize with concurrent writers.

## Recovery rules

| In-flight state at crash | Recovery action | Resulting state | recovery_required | recovery_reason |
|---|---|---|---|---|
| `Running` | Mark for recovery | `RecoveryRequired` | cleared (0) | "execution in-flight" |
| `Cancelling` | Mark for recovery | `RecoveryRequired` | cleared (0) | "cancellation effect uncertain" |
| `Waiting` | Mark as failed | `Failed` | cleared (0) | "waiting at crash" |
| `Created`, `Validating`, `Queued`, `Succeeded`, `Failed`, `Cancelled`, `TimedOut`, `Expired` | None (left alone) | unchanged | unchanged | unchanged |

## Properties

- **Idempotent**: Running `recover()` multiple times produces the same result. Already-recovered tasks (with `recovery_required = 0`) are skipped.
- **Terminal states never reopen**: `Succeeded`, `Failed`, `Cancelled`, `TimedOut`, `Expired` are never modified by recovery.
- **Atomic**: All recovery updates run inside one `BEGIN IMMEDIATE` transaction; either all commit or none.
- **CAS-safe**: Recovery does not modify `version` or `generation`; it only sets state, recovery_required, recovery_reason, and recovered_at_ms.

## Interface

```rust
pub fn recover(&mut self, clock: u64) -> MitraResult<Vec<RecoveryRecord>>
```

Returns a `Vec<RecoveryRecord>` with one entry per task acted upon:
- `task_id: TaskId`
- `from_state: TaskState` (state before recovery)
- `to_state: TaskState` (`RecoveryRequired` or `Failed`)
- `reason: String` (why recovery was needed)

## Schema additions (v2)

The `tasks` table includes three recovery bookkeeping columns:

| Column | Type | Nullable | Meaning |
|---|---|---|---|
| `recovery_required` | INTEGER | No (0/1) | Whether recovery is required after crash |
| `recovery_reason` | TEXT | Yes | Reason recovery is required |
| `recovered_at_ms` | INTEGER | Yes | When recovery was performed |

## Tests

| Test | Verifies |
|---|---|
| `recover_marks_in_flight_tasks` | Running→RecoveryRequired, Cancelling→RecoveryRequired, Waiting→Failed |
| `recover_is_idempotent` | Second recover() call acts on no tasks |
| `recover_leaves_terminal_states_alone` | Terminal states are not modified |
| `recovery_flag_cleared_when_acted_on` | recovery_required cleared after recovery |
| `recovery_required_list_empty_when_none` | No tasks flagged when none need recovery |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[TEST_REPORT]]
