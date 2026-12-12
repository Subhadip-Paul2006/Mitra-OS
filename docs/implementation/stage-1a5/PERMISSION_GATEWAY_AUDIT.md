# Permission Gateway Audit

## Component

`crates/mitra-core/src/permission.rs` — `PermissionGateway`, `DenyAllPolicy`, `RestrictedPolicy`, `RevocationStore`, `PermissionContext`, `ActionId`, `ResourceScope`, `ReceiptId`, `Decision`, `Receipt`.

## Design Overview

The permission gateway is **fail-closed**: every action requires an explicit allow decision from the policy, and any denial or revocation blocks subsequent actions. The architecture layers three components:

1. **DenyAllPolicy** — denies every `(action, scope)` pair unconditionally. Safe default; never allows anything.
2. **RestrictedPolicy** — allows only exact `(action, scope)` pairs pre-registered in an allow-list. No wildcards, no pattern matching, no implicit grants.
3. **RevocationStore** — tracks revoked consent receipt IDs; checked **before** any policy decision. Once a consent receipt is revoked, all decisions referencing it are denied.

## Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Fail-closed default | `DenyAllPolicy::decide` returns `Denied` for all inputs | Unit tests: `deny_all_policy_denies_everything` |
| Exact-pair allow-listing | `RestrictedPolicy` stores `HashSet<(ActionId, ResourceScope)>`; `decide` checks exact membership | Unit tests: `restricted_policy_allows_only_listed_pairs` |
| Revocation checked before policy | `PermissionGateway::decide` consults `RevocationStore` first; revoked consent short-circuits to `Denied` | Unit tests: `revoked_consent_is_denied` |
| Receipt audit logging | Every decision produces a `Receipt` with `receipt_id`, `decision`, `actor`, `capability`, `target`, `timestamp` | Unit tests: `receipt_is_auditable` |
| Context validation | `validate_context` rejects empty actor, empty capability, empty target, expired consent | Unit tests: `missing_context_fields_are_denied`, `expired_consent_is_denied` |
| Monotonic receipt IDs | `ReceiptId` assigned from `AtomicU64` counter | Code inspection |
| Decision receipt as consent bypass prevented | Consent receipt IDs are distinct from decision receipt IDs; gateway validates consent receipts separately | Adversarial test: `decision_receipt_id_as_consent_receipt_does_not_bypass` |

## Adversarial Test Coverage

The following adversarial test targets the permission gateway:

- **`revoked_consent_denies_all_subsequent_decisions`** — Revokes consent receipt 7, then verifies every subsequent `decide()` call returns `Denied` regardless of action/scope. **PASSED.**
- **`decision_receipt_id_as_consent_receipt_does_not_bypass`** — Attempts to pass a decision receipt ID as the consent receipt; gateway rejects it because consent receipts are validated independently. **PASSED.**

## Strengths

- Fail-closed by design: no implicit allow paths.
- Revocation is checked before policy evaluation, so revoked consent cannot be bypassed by policy configuration.
- Receipt IDs are monotonically assigned, preventing ID reuse or prediction attacks.
- Context validation rejects empty/missing fields and expired consent.

## Limitations (Documented)

- `RestrictedPolicy` allow-list is static at construction; no runtime add/remove of allowed pairs (by design — Stage 1A is foundation only).
- No time-based or context-aware policy conditions (beyond consent expiration).
- `PermissionGateway` does not itself enforce authorization of consequential actions — callers must invoke `gateway.decide()` before acting; no automatic enforcement wrapper exists at this layer.

## Related Findings

- Finding F-07 (see [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md)): Permission gateway lacks automatic enforcement — callers must remember to call `decide()` before consequential actions.

## Cross-References

- [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) — Task admission requires gateway authorization
- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — All findings and dispositions
- [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md) — Pre-conditions for Stage 1B