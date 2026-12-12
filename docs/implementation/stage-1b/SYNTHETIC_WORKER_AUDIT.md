# Synthetic Worker Audit — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## SyntheticWorker

A cooperative, synthetic (non-production) worker used for testing cancellation behavior. Performs no real command execution, filesystem access, or network access.

### Flow

```
run(token, step):
  loop:
    if token.is_confirmed(): return Cancelled { steps_completed }
    if !step(steps_completed): return Completed { steps_completed }
    steps_completed += 1
```

### Properties

| Property | Implementation | Status |
|---|---|---|
| Cooperative | Checks `token.is_confirmed()` every iteration | Implemented |
| Advisory request only | `token.is_cancelled()` (Requested) does NOT stop worker | Implemented |
| Confirmed stops | `token.is_confirmed()` stops worker immediately | Implemented |
| No side effects | No command execution, filesystem, or network access | Implemented |
| Bounded | Step count limited by closure's return value | Implemented |

## WorkerOutcome

```rust
pub enum WorkerOutcome {
    Completed { steps_completed: u64 },
    Cancelled { steps_completed: u64 },
}
```

## Tests

| Test | Verifies |
|---|---|
| `worker_completes_without_cancellation` | Worker completes all steps when token is Idle |
| `requested_but_not_confirmed_does_not_stop_worker` | Requested state does not stop worker |
| `confirmed_cancellation_stops_worker` | Confirmed token stops worker mid-step |
| `already_confirmed_token_stops_worker_immediately` | Pre-confirmed token stops worker before first step |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[CANCELLATION_AUDIT]], [[TEST_REPORT]]
