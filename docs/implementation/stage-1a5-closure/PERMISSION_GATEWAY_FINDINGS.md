# Permission Gateway Findings

Component: `crates/mitra-core/src/permission.rs`

## PG-01: Default-deny guarantee (verified PASS)

- **Evidence**: `DenyAllPolicy::decide()` returns `RawDecision::Denied` for every input. `RestrictedPolicy::decide()` returns `Allowed` only when an exact `(ActionId, ResourceScope)` pair exists in the allow-list.
- **Test**: `deny_all_rejects_every_valid_context`, `restricted_policy_allows_only_listed_pairs` (both pass).
- **Severity**: None (design property, verified).

## PG-02: Revocation checked before policy (verified PASS)

- **Evidence**: `PermissionGateway::decide()` checks `self.revocation.is_revoked(consent_id)` at line 289, before calling `self.policy.decide()` at line 301. Revoked consent short-circuits to `Denied`.
- **Test**: `revoked_consent_is_denied`, `revoked_consent_denies_all_subsequent_decisions` (both pass).
- **Severity**: None (design property, verified).

## PG-03: Consent vs decision receipt separation (verified PASS)

- **Evidence**: Consent receipt IDs and decision receipt IDs share the same `ReceiptId(u64)` type and the same monotonic counter. The gateway does not distinguish consent receipts from decision receipts when revoking — `gateway.revoke(&id)` accepts any receipt ID. However, `validate_context` and revocation checks only consult `consent_receipt_id`, so a decision receipt ID passed as consent is treated as a consent receipt ID for revocation purposes but does not itself authorize.
- **Test**: `decision_receipt_id_as_consent_receipt_does_not_bypass`, `receipt_replay_does_not_authorize_different_action` (both pass).
- **Severity**: LOW — Type confusion between receipt kinds is prevented by the gateway checking only `consent_receipt_id`, but the type system does not distinguish consent vs decision receipts. A future refactor should introduce distinct types.

## PG-04: Context validation rejects missing/expired fields (verified PASS)

- **Evidence**: `validate_context()` rejects empty actor, empty capability, empty target, and expired consent (`expiry_ms < now_ms()`). Returns `MitraError::Permission`.
- **Test**: `missing_context_fields_are_denied`, `expired_consent_is_denied` (both pass).
- **Severity**: None (design property, verified).

## PG-05: Receipt audit logging (verified PASS)

- **Evidence**: Every `decide()` call produces a `Receipt` with id, action, scope, actor, outcome, timestamp, revoked flag. Receipts are recorded via `self.record()`. `receipts()` and `receipt_count()` expose the audit log.
- **Test**: `receipt_is_auditable` (passes).
- **Severity**: None (design property, verified).

## PG-06: No automatic enforcement at execution boundary (FINDING)

- **Evidence**: `PermissionGateway` is a standalone decision service. No middleware, wrapper, or execution boundary calls `decide()` automatically before task admission, lifecycle transitions, or action execution. The CLI `permission-demo` manually calls `decide()`. The lifecycle `Task::transition()` never consults the gateway. The `TaskTable` has no permission awareness.
- **Impact**: A caller can bypass authorization by simply not calling `gateway.decide()`. The gateway decision is informational unless the caller chooses to act on it.
- **Preconditions**: Any code path that performs a consequential action without first calling `gateway.decide()`.
- **Remediation**: Introduce an authorization-aware execution boundary (e.g., `AuthorizedTaskTable`, `AuthorizedLifecycle`, or middleware wrapper) that requires a valid `Decision::Allowed` before permitting state transitions or actions.
- **Severity**: MEDIUM — This is a design gap, not a code defect. The gateway itself is correct; it is simply not enforced anywhere.
- **Classification**: B (missing enforcement required before privileged functionality).

## PG-07: Lock poisoning on RevocationStore can treat revoked as not-revoked (FINDING)

- **Evidence**: `RevocationStore::is_revoked()` at line 144 uses `.map(|guard| guard.contains(id)).unwrap_or(false)`. If a thread panics while holding the `Mutex<HashSet<ReceiptId>>` lock, the mutex is poisoned and `is_revoked()` returns `false` — treating a revoked consent as not revoked.
- **Impact**: After a panic while holding the revocation lock, subsequent decisions may authorize using a revoked consent receipt.
- **Preconditions**: A thread must panic while holding the `RevocationStore` mutex lock. This requires a panic in `revoke()`, `is_revoked()`, or `clear()`.
- **Remediation**: On lock poison, fail closed: return `true` (treat as revoked) rather than `false`. Or use `expect()`/`unwrap()` to propagate the poison as an error rather than silently degrading.
- **Severity**: MEDIUM — Fail-open on revocation after a panic violates the fail-closed principle.
- **Classification**: A (current implementation defect).

## PG-08: Lock poisoning on RestrictedPolicy degrades to deny (fail-closed)

- **Evidence**: `RestrictedPolicy::decide()` uses `.map(|guard| guard.iter().any(...)).unwrap_or(false)`. On poison, returns `false` — deny. This is fail-closed and acceptable.
- **Severity**: None (acceptable behavior).

## PG-09: `revoke()` accepts any receipt ID, not just consent receipts

- **Evidence**: `PermissionGateway::revoke()` delegates to `RevocationStore.revoke()` with no validation that the ID corresponds to a consent receipt. A decision receipt ID can be revoked, and subsequently any context presenting that ID as `consent_receipt_id` will be denied.
- **Impact**: Not a security defect (revoking a decision receipt as consent only causes denial, not authorization). However, it blurs the receipt-type boundary.
- **Severity**: LOW — No authorization bypass possible, but receipt-type hygiene is weak.
- **Classification**: D (future-stage hardening recommendation).

## Summary

| Finding | Severity | Classification |
|---------|----------|----------------|
| PG-06: No automatic enforcement boundary | MEDIUM | B |
| PG-07: RevocationStore lock poisoning fail-open | MEDIUM | A |
| PG-03: Consent/decision receipt type confusion | LOW | D |
| PG-09: revoke() accepts any receipt ID | LOW | D |

**Permission gateway: PARTIAL** — The gateway logic itself is correct and fail-closed, but no automatic enforcement boundary exists, and lock poisoning on revocation is fail-open.