# Adversarial Test Results

## Test File: `crates/mitra-core/tests/adversarial_security.rs`

9 adversarial security tests, all discoverable by `cargo test --workspace`, all passing.

## Test Results

| # | Test | Target | Result |
|---|------|--------|--------|
| 1 | `revoked_consent_denies_all_subsequent_decisions` | Permission gateway revocation | PASSED |
| 2 | `decision_receipt_id_as_consent_receipt_does_not_bypass` | Permission gateway receipt separation | PASSED |
| 3 | `cancellation_before_task_start` | Task lifecycle cancellation from Created | PASSED |
| 4 | `cancellation_during_execution` | Task lifecycle cancellation from Running | PASSED |
| 5 | `error_propagates_through_gateway_and_lifecycle` | Error propagation (gateway → lifecycle) | PASSED |
| 6 | `receipt_replay_does_not_authorize_different_action` | Permission gateway receipt replay | PASSED |
| 7 | `concurrent_authorization_decision_ids_unique` | Permission gateway concurrent receipt IDs | PASSED |
| 8 | `duplicate_task_id_replaces_previous` | TaskTable duplicate ID handling | PASSED |
| 9 | `acknowledge_cancellation_without_cancelling_rejected` | Cancellation state mismatch | PASSED |

**Total: 9 passed, 0 failed.**

## Test Designs

### T-1: Revoked consent denies all subsequent decisions

**Scenario**: Consent receipt 9 is granted, a decision is allowed, then the consent is revoked. Five subsequent decisions using the same consent receipt ID must all be denied.

**Attack modeled**: An attacker continues acting after consent revocation, hoping the gateway doesn't check revocation on every call.

**Expected**: Every `decide()` after revocation returns `Denied` regardless of action/scope.

**Result**: PASSED — RevocationStore checked before policy on every call.

### T-2: Decision receipt ID as consent receipt does not bypass

**Scenario**: A decision is made (generating a decision receipt). That receipt ID is then reused as `consent_receipt_id` in a new context.

**Attack modeled**: Receipt-type confusion — using a decision receipt as if it were a consent receipt.

**Expected**: Gateway denies because consent receipts are validated independently of decision receipts.

**Result**: PASSED — Consent and decision receipt IDs are distinct logical namespaces.

### T-3: Cancellation before task start

**Scenario**: `request_cancellation()` called on a task in `Created` state.

**Attack modeled**: Cancellation requested before admission, testing for panics or invalid transitions.

**Expected**: No panic; task transitions to `Cancelling`; acknowledge transitions to `Cancelled`.

**Result**: PASSED — Cancellation is orthogonal to task state; safe from `Created`.

### T-4: Cancellation during execution

**Scenario**: Task transitions through Validating→Queued→Running, then cancellation requested and acknowledged with uncertain effect.

**Attack modeled**: Cancellation during active execution should transition cleanly without state corruption.

**Expected**: `Running → Cancelling → RecoveryRequired` (uncertain effect).

**Result**: PASSED — Clean transition through Cancelling to RecoveryRequired.

### T-5: Error propagates through gateway and lifecycle

**Scenario**: Gateway returns `Err` for missing context fields. Task attempts invalid transition `Created → Running`.

**Attack modeled**: Errors must not cause state corruption or panic.

**Expected**: Gateway returns `Err`; lifecycle transition returns `Err`; task state unchanged.

**Result**: PASSED — Errors propagate as `Err`, state unchanged.

### T-6: Receipt replay does not authorize different action

**Scenario**: A decision receipt for `file:read` is generated. That receipt ID is reused as `consent_receipt_id` for `file:delete`.

**Attack modeled**: Receipt replay — reusing a receipt ID to authorize a different action/scope.

**Expected**: Denied — the receipt ID does not confer authorization for a different action.

**Result**: PASSED — Receipt IDs are bound to their original decision context.

### T-7: Concurrent authorization decision IDs unique

**Scenario**: 8 concurrent threads each call `gateway.decide()` through the same gateway.

**Attack modeled**: Race condition causing duplicate or corrupted receipt IDs.

**Expected**: 8 unique receipt IDs, no duplicates, no errors.

**Result**: PASSED — `AtomicU64` counter produces unique IDs under concurrency.

### T-8: Duplicate task ID replaces previous

**Scenario**: Two `Task` instances with the same `TaskId` are inserted into `TaskTable`.

**Attack modeled**: Duplicate ID handling — second insert should replace, not accumulate.

**Expected**: First insert returns `None`; second insert returns the previous task; table length remains 1.

**Result**: PASSED — `HashMap.insert()` semantics correctly replace.

### T-9: Acknowledge cancellation without Cancelling rejected

**Scenario**: `acknowledge_cancellation()` called on a task not in `Cancelling` state.

**Attack modeled**: Spurious acknowledgment should not corrupt state.

**Expected**: `Err` returned; task state unchanged.

**Result**: PASSED — State guard prevents invalid acknowledgment.

## Coverage Assessment

| Area | Coverage | Notes |
|------|----------|-------|
| Default-deny | Covered | Unit test `deny_all_rejects_every_valid_context` |
| Revoked consent | Covered | T-1, unit test `revoked_consent_is_denied` |
| Receipt separation | Covered | T-2, T-6 |
| Receipt replay | Covered | T-6 |
| Concurrent auth | Covered | T-7 |
| Cancellation before start | Covered | T-3 |
| Cancellation during execution | Covered | T-4 |
| Cancellation state mismatch | Covered | T-9 |
| Error propagation | Covered | T-5 |
| Duplicate task ID | Covered | T-8 |
| Terminal-state resurrection | Covered | Unit test `terminal_state_protected` |
| CAS stale transition | Covered | Unit test `cas_stale_rejected` |
| Secret redaction | Covered | Unit test `sensitive_fields_are_redacted` |
| Malformed CLI input | Not covered | CLI smoke tests are orphaned (not executed) |

**Gap**: CLI smoke tests (`tests/cli_smoke.rs`) are not executed by Cargo. Malformed CLI input handling is not verified by any executed test.