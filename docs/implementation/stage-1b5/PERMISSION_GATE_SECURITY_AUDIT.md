# Permission Gate Security Audit — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Source inspected

- `crates/mitra-core/src/permission.rs` — `PermissionGateway`, `RevocationStore`, policies (`DenyAllPolicy`, `RestrictedPolicy`), `PermissionContext`, `Decision`, `Receipt`
- `crates/mitra-core/src/execution.rs` — `ExecutionGate<P>`, `GateOutcome`
- `crates/mitra-core/src/persistence.rs` — `record_audit` (not wired into permission decisions)
- `crates/mitra-core/tests/adversarial_security.rs` — 9 adversarial tests

## Default-deny

| Test | Result |
|---|---|
| `deny_all_rejects_every_valid_context` | `DenyAllPolicy` returns `RawDecision::Denied` for every request; `ExecutionGate` with `DenyAllPolicy` never executes (`denied_operation_is_not_run`) |

**Verdict:** Default-deny is correctly implemented. No bypass flag exists in `ExecutionGate` or `PermissionGateway`.

## Authorization at execution time

`ExecutionGate::execute()` calls `gateway.decide()` on every invocation and only runs the operation when `Decision::Allowed`. Verified by `allowed_operation_runs_once` and `denied_operation_is_not_run`.

## Scope mismatch

`RestrictedPolicy::decide` matches on exact `(ActionId, ResourceScope)` pairs. Scope mismatch is denied. Verified by `restricted_policy_allows_only_listed_pairs` and CLI `permission-demo`.

## Action mismatch

Same exact-pair matching; unlisted action is denied. Verified by `restricted_policy_allows_only_listed_pairs` and `receipt_replay_does_not_authorize_different_action`.

## Consent expiry

`validate_context` rejects `expiry_ms < now_ms()` with `MitraError::Permission`. Verified by `expired_consent_is_denied`.

## Consent revocation

`RevocationStore::is_revoked` is checked in `PermissionGateway::decide` before policy evaluation. Revoked consent → `Decision::Denied`. Propagates lock poison as error (fail-closed). Verified by `revoked_consent_is_denied`, `revoked_consent_denies_all_subsequent_decisions`, `revocation_poison_fails_closed`.

## Receipt replay

`receipt_replay_does_not_authorize_different_action`: reusing a decision receipt ID as `consent_receipt_id` for a different action/scope is denied. Verified.

## Receipt confusion

`decision_receipt_id_as_consent_receipt_does_not_bypass`: revoking a decision receipt ID and then reusing it as consent is denied (fail-closed). Verified.

## Authorization context substitution

`validate_context` requires non-empty `actor`, `capability`, `target`. Missing fields → `Err`. Verified by `missing_context_fields_are_denied`.

## Missing audit events

**Finding MEDIUM-03:** Permission decisions are recorded in-memory (`PermissionGateway.receipts: Mutex<Vec<Receipt>>`) but are NOT persisted to the `audit_records` SQLite table. `record_audit` exists on `TaskStore` but is not called from `PermissionGateway::decide` or `ExecutionGate::execute`. After process restart, all decision receipts are lost. This means no durable audit trail of authorization decisions exists.

## Error propagation

`PermissionGateway::decide` propagates `validate_context` errors, policy errors, and `is_revoked` errors as `MitraResult<Decision>`. `ExecutionGate::execute` propagates gateway errors via `?`. Verified by `error_propagates_through_gateway_and_lifecycle`.

## Lock poisoning

`RevocationStore::revoke/is_revoked/clear` return `MitraResult`, propagating `Mutex` lock poison as `MitraError::Permission`. `PermissionGateway::decide` propagates `is_revoked()?` errors, so an unavailable revocation store denies rather than authorizes. Fail-closed. Verified by `revocation_poison_fails_closed`.

## Concurrent revocation

`RevocationStore` uses `Mutex<HashSet<ReceiptId>>`. Concurrent revocation/checks are serialized by the mutex. No race condition found in source. Concurrent authorization test (`concurrent_authorization_decision_ids_unique`) verifies unique receipt IDs under concurrency (AtomicU64 `fetch_add` with `Ordering::Relaxed`).

**Observation:** `next_id` uses `Ordering::Relaxed`. For receipt ID uniqueness under concurrency, `Relaxed` is sufficient for atomicity of the fetch-add operation itself, but there is no happens-before relationship between receipt creation and other memory. This does not cause duplicate IDs (the fetch-add itself is atomic), so it is not a defect, just a note.

## Time-of-check/time-of-use (TOCTOU)

`ExecutionGate::execute()`:
1. Calls `gateway.decide()` — checks policy + revocation at time T1
2. If `Allowed`, runs `operation()` at time T2

Between T1 and T2, the consent could be revoked. The operation would still execute because the decision was already made. This is a genuine TOCTOU window:
- **Finding MEDIUM-04:** No re-check of revocation inside `ExecutionGate::execute()` after the operation completes, and no way to abort an in-flight operation if consent is revoked mid-execution. The security guarantee is: "the operation is authorized at the moment of the decision," not "the operation is authorized for its entire duration." For long-running synthetic operations, consent could be revoked after the gate opens but before the operation finishes.

## Public API bypass opportunities

`PermissionGateway<P>::decide` is public. `ExecutionGate::execute` is public. There is no way to execute through `ExecutionGate` without going through `gateway.decide`. A caller could bypass the gate entirely by calling `gateway.decide()` directly and then running code, but that is the caller's choice, not a bypass of the gate's enforcement. The gate enforces on its own `execute()` method.

## Missing permission audit persistence (cross-ref)

Permission decisions produce `Receipt` objects stored in-memory only. `TaskStore::record_audit` is available but not wired into the permission path. This duplicates Finding MEDIUM-03.

## Verdict

**Permission enforcement: PARTIAL.** Fail-closed deny-by-default, revocation-aware, scope/action exact matching, consent expiry, lock poisoning handled, concurrent safety verified. Two findings: (1) permission decisions not durably audited to SQLite, (2) TOCTOU window between decision and operation execution where consent revocation is not re-checked.
