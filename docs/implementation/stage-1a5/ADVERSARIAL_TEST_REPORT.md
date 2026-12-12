# Adversarial Test Report

## Test File

`tests/adversarial_security.rs` (workspace root integration test)

5 adversarial security tests targeting the Stage 1A foundation:

1. `revoked_consent_denies_all_subsequent_decisions`
2. `decision_receipt_id_as_consent_receipt_does_not_bypass`
3. `cancellation_before_task_start`
4. `cancellation_during_execution`
5. `error_propagates_through_gateway_and_lifecycle`

## Test Results

| Test | Target | Result |
|------|--------|--------|
| `revoked_consent_denies_all_subsequent_decisions` | Permission gateway (RevocationStore) | PASSED |
| `decision_receipt_id_as_consent_receipt_does_not_bypass` | Permission gateway (consent validation) | PASSED |
| `cancellation_before_task_start` | Task lifecycle (Created state + cancellation) | PASSED |
| `cancellation_during_execution` | Task lifecycle (Running state + cancellation) | PASSED |
| `error_propagates_through_gateway_and_lifecycle` | Error propagation (gateway → lifecycle) | PASSED |

**Total: 5 passed, 0 failed.**

## Test Design Rationale

### Test 1: Revoked consent denies all subsequent decisions

**Scenario**: A consent receipt is revoked, then multiple `decide()` calls are made with different action/scope pairs.

**Attack modeled**: An attacker attempts to continue acting after their consent has been revoked, hoping the gateway doesn't check revocation on every call.

**Expected behavior**: Every `decide()` call after revocation returns `Denied`, regardless of action or scope.

**Result**: PASSED — RevocationStore is checked before policy evaluation on every call.

### Test 2: Decision receipt ID as consent receipt does not bypass

**Scenario**: An attempt is made to use a decision receipt ID as if it were a consent receipt ID.

**Attack modeled**: An attacker confuses receipt types, hoping a decision receipt (which may have a different ID space) can be substituted for a consent receipt to bypass authorization.

**Expected behavior**: The gateway validates consent receipts independently and rejects the substitution.

**Result**: PASSED — Consent and decision receipt IDs are distinct namespaces.

### Test 3: Cancellation before task start

**Scenario**: `request_cancellation()` is called on a task still in `Created` state.

**Attack modeled**: Cancellation is requested before a task has been admitted or started, testing for panics or invalid state transitions.

**Expected behavior**: No panic; cancellation request is recorded safely; task lifecycle remains consistent.

**Result**: PASSED — Cancellation is orthogonal to task state; no invalid transitions.

### Test 4: Cancellation during execution

**Scenario**: `request_cancellation()` is called on a task in `Running` state, followed by `acknowledge_cancellation()`.

**Attack modeled**: Cancellation during active execution should transition cleanly to a terminal cancelled state without state corruption.

**Expected behavior**: Task transitions `Running → Cancelling → Cancelled` (terminal).

**Result**: PASSED — Clean transition through Cancelling to terminal Cancelled.

### Test 5: Error propagates through gateway and lifecycle

**Scenario**: Permission gateway returns `Denied`; task attempts to advance from `AwaitingAuthorization` to `Scheduled`.

**Attack modeled**: A denied authorization must not result in state corruption or unauthorized state advancement.

**Expected behavior**: Error is propagated; task remains in `AwaitingAuthorization`; no state advancement occurs.

**Result**: PASSED — Errors propagate correctly; no unauthorized state transitions.

## Test File Discovery Note

The root `tests/` directory integration test file `tests/adversarial_security.rs` is discovered and run by `cargo test --workspace`. All 5 tests execute as part of the workspace test suite alongside the 29 inline unit tests.

## Limitations

- Adversarial tests cover the core security components (permission gateway, task lifecycle, cancellation, error propagation) but do not cover future Stage 1B components (scheduler, persistence, vault, connectors) — these do not exist yet.
- No fuzzing or property-based testing; tests are deterministic scenario tests.
- Tests run in-process with `FakeClock`/`SystemClock`; no distributed or network adversarial scenarios.

## Cross-References

- [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md) — Tests 1 and 2 targets
- [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) — Tests 3 and 4 targets
- [CONFIG_LOGGING_ERROR_AUDIT.md](./CONFIG_LOGGING_ERROR_AUDIT.md) — Test 5 target
- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — All findings and dispositions