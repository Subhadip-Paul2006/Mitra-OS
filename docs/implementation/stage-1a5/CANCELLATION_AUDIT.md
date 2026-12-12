# Cancellation Audit

## Component

`crates/mitra-core/src/cancellation.rs` — `CancellationToken` with `AtomicU8` state machine (`IDLE=0`, `REQUESTED=1`, `CONFIRMED=2`).

## Design Overview

Cancellation is **cooperative** and **two-phase**:

1. `request()` — atomically transitions `IDLE → REQUESTED`. Idempotent: repeated requests are safe.
2. `confirm()` — atomically transitions `REQUESTED → CONFIRMED`. Only valid after `request()`; no resurrection from `CONFIRMED`.

States:
- `IDLE (0)` — Not cancelled
- `REQUESTED (1)` — Cancellation requested, not yet confirmed
- `CONFIRMED (2)` — Cancellation confirmed (terminal)

No transition back from `CONFIRMED` to any other state (no resurrection).

## Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Request ≠ Confirm | Two distinct methods; `confirm()` requires prior `request()` | Unit tests: `request_then_confirm`, `confirm_without_request_fails` |
| Idempotent request | `compare_exchange` loop on `IDLE → REQUESTED`; repeated calls are no-ops after first | Unit tests: `idempotent_request` |
| No resurrection | `CONFIRMED` is terminal; no path back to `IDLE` or `REQUESTED` | Unit tests: `no_resurrection_after_confirmed` |
| Race-safe compare_exchange | All transitions use `compare_exchange` loops with `Ordering::SeqCst` | Code inspection |
| `is_cancelled()` | Returns `true` for both `REQUESTED` and `CONFIRMED` | Unit tests |
| `is_confirmed()` | Returns `true` only for `CONFIRMED` | Unit tests |
| Concurrent request convergence | Multiple concurrent `request()` calls converge to `REQUESTED` exactly once | Unit tests: `concurrent_requests_converge` |

## Adversarial Test Coverage

The following adversarial tests target cancellation:

- **`cancellation_before_task_start`** — Cancellation requested on a task in `Created` state; no panic, no invalid transition. **PASSED.**
- **`cancellation_during_execution`** — Cancellation requested during `Running`; transitions through `Cancelling` to terminal `Cancelled`. **PASSED.**

## Strengths

- `AtomicU8` with `SeqCst` ordering provides strong race safety guarantees.
- Two-phase design separates request from confirmation, allowing tasks to observe and respond to cancellation before confirming.
- Idempotent by design — no double-request errors.
- No resurrection — cancelled tasks cannot be revived.

## Limitations (Documented)

- Cancellation is advisory, not enforced — the task must check `is_cancelled()` and act; no automatic preemption.
- No timeout-based auto-cancellation (by design — Stage 1A foundation).
- No cancellation propagation to child tasks or subtasks (no task hierarchy exists yet).

## Related Findings

- Finding F-05: Cancellation is advisory only; no enforcement mechanism (see [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md)).

## Cross-References

- [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) — Task lifecycle uses cancellation for Cancelling state
- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — All findings and dispositions