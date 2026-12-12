# Task Lifecycle Audit — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## TaskState

```
Created → Validating → Queued → Running → Succeeded
                          ↓         ↓         ↓
                       Cancelling → Cancelled
                          ↓         ↓         ↓
                       Waiting → Failed
                          ↓
                    RecoveryRequired → (manual intervention)
                          ↓
                    TimedOut ← Expired (terminal)
```

### Terminal states

`Succeeded`, `Failed`, `Cancelled`, `TimedOut`, `Expired` — never reopen.

### CAS

All transitions validate `(task_id, state_version, attempt_generation)` before applying. Stale CAS rejects with state unchanged.

## Allowed transitions

| From → To | Allowed? | Notes |
|---|---|---|
| `Created → Validating` | ✅ | Initial validation |
| `Validating → Queued` | ✅ | After validation passes |
| `Queued → Running` | ✅ | Task admitted to execution |
| `Running → Succeeded` | ✅ | Normal completion |
| `Running → Cancelling` | ✅ | Cancellation requested during execution |
| `Cancelling → Cancelled` | ✅ | Cancellation confirmed |
| `Cancelling → RecoveryRequired` | ✅ | Crash during cancellation |
| `Running → RecoveryRequired` | ✅ | Crash during execution |
| `Waiting → Failed` | ✅ | Crash while waiting |
| `Running → Failed` | ✅ | Execution failure |
| `Queued → Failed` | ✅ | Queue failure |
| Any → terminal | ❌ | Terminal states reject all transitions |
| Stale CAS | ❌ | Version/generation mismatch rejects |

## Interface

```rust
pub struct Task {
    pub id: TaskId,
    pub state: TaskState,
    pub version: StateVersion,
    pub generation: AttemptGeneration,
    // ...
}

impl Task {
    pub fn transition(&mut self, to: TaskState, reason: &str) -> MitraResult<()>
    pub fn transition_cas(&mut self, to: TaskState, expected_version: StateVersion, expected_generation: AttemptGeneration, reason: &str) -> MitraResult<()>
    pub fn request_cancellation(&mut self, reason: &str) -> MitraResult<()>
    pub fn acknowledge_cancellation(&mut self, certain: bool) -> MitraResult<()>
}
```

## Tests

| Test | Verifies |
|---|---|
| `full_valid_path_advances_version` | Created → Validating → Queued → Running → Succeeded with version increments |
| `invalid_transition_rejected_and_state_unchanged` | Invalid transitions rejected; state unchanged |
| `terminal_state_protected` | Terminal states reject all transitions |
| `cas_stale_rejected` | Stale CAS rejected; state unchanged |
| `cancellation_request_idempotent` | Repeated cancel requests are idempotent |
| `acknowledge_cancellation_certain_and_uncertain` | Certain → Cancelled; uncertain → RecoveryRequired |
| `cancellation_on_terminal_rejected` | Cancellation on terminal state rejected |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[RECOVERY_CONTRACT]], [[IMPLEMENTATION_SUMMARY]]
