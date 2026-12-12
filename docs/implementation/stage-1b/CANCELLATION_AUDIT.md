# Cancellation Audit — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## CancellationToken

State machine: `Idle → Requested → Confirmed`

| Method | Transition | Returns | Idempotent |
|---|---|---|---|
| `request()` | `Idle → Requested` | `true` on first, `false` on repeat | Yes |
| `request()` | `Requested → Requested` | `false` | Yes |
| `request()` | `Confirmed → Confirmed` | `false` (no resurrection) | Yes |
| `confirm()` | `Requested → Confirmed` | `true` on first, `false` on repeat | Yes |
| `confirm()` | `Idle → Idle` | `false` (no-op, requires request first) | Yes |
| `confirm()` | `Confirmed → Confirmed` | `false` | Yes |

### Properties

- **Request ≠ confirm**: A mere request is advisory; only `confirm()` stops the `SyntheticWorker`.
- **Idempotent**: Repeated `request()` or `confirm()` calls have no additional effect.
- **No resurrection**: Once `Confirmed`, `request()` returns `false` and state stays `Confirmed`.
- **Race-safe**: `compare_exchange_weak` with `AcqRel` ordering; concurrent requests/confirms converge deterministically.

## SyntheticWorker

| Property | Implementation | Status |
|---|---|---|
| Cooperative | Checks `token.is_confirmed()` on every iteration; stops only when confirmed | Implemented |
| Advisory request | `token.is_cancelled()` (Requested state) does NOT stop the worker | Implemented |
| Step closure | `step(u64) -> bool`; returns `false` to finish, `true` to continue | Implemented |
| No real execution | Worker performs no command execution, filesystem access, or network access | Implemented |
| `WorkerOutcome` | `Completed { steps_completed }` or `Cancelled { steps_completed }` | Implemented |

## Tests

| Test | Verifies |
|---|---|
| `request_is_idempotent_and_not_confirmation` | Request sets state to Requested; not Confirmed; idempotent |
| `confirmation_is_separate_and_idempotent` | Cannot confirm before request; confirm idempotent |
| `no_resurrection_after_confirmation` | After confirm, request returns false; state stays Confirmed |
| `concurrent_requests_converge` | 8 concurrent requests converge to Requested |
| `concurrent_request_and_confirm_converge` | 4 requests + 4 confirms converge to Confirmed |
| `worker_completes_without_cancellation` | Worker completes all steps when token is Idle |
| `requested_but_not_confirmed_does_not_stop_worker` | Requested (not confirmed) does not stop worker |
| `confirmed_cancellation_stops_worker` | Confirmed token stops worker mid-step |
| `already_confirmed_token_stops_worker_immediately` | Pre-confirmed token stops worker before first step |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[IMPLEMENTATION_SUMMARY]], [[SECURITY_REVIEW]]
