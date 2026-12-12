# Receipt Safety — Stage 1B Prep

## Scope

Loop D: minimal receipt typing for current security correctness. Larger
redesign deferred to Stage 1B. No production code changed.

## Finding

F-07 / PG-03 (consent vs decision receipt type confusion) and F-08 / PG-09
(`revoke()` accepts any receipt ID) are both **Classification D** (future
hardening) and **Severity LOW**.

**Current state:** `ReceiptId(pub u64)` is a single newtype used for both
consent and decision receipts, drawn from the same monotonic counter. The
gateway only consults `PermissionContext.consent_receipt_id` for revocation
checks, so a decision receipt ID passed as `consent_receipt_id` is treated as a
consent ID for revocation purposes but does not itself authorize — verified by
`decision_receipt_id_as_consent_receipt_does_not_bypass` and
`receipt_replay_does_not_authorize_different_action`.

**Exploitability:** None for authorization bypass. Revoking a decision receipt
ID only causes denial, never authorization. Receipt-type hygiene is weak but
there is no security impact at Stage 1A.

**Decision:** No minimal typing change introduced at this stage. Introducing
distinct `ConsentReceiptId` / `DecisionReceiptId` types would be a larger API
redesign correctly deferred to Stage 1B per the AGENTS.md constraint
("documentation, research, architecture design and governance only until the
owner explicitly authorizes implementation").

**Tests covering the boundary:** Both receipt-replay and confused-deputy tests
live in `crates/mitra-core/tests/adversarial_security.rs` and pass.

**Cross-refs:** [[SECURITY_FINDINGS_REGISTER]] (F-07, F-08),
[[PERMISSION_GATEWAY_FINDINGS]] (PG-03, PG-09)

## Validation

- `cargo test --workspace`: 49 passed, 0 failed — receipt-related tests pass.
