# Security Remediation — Stage 1B Prep

## Scope

F-01 only. No other production code was changed. Stage 1B feature implementation remains not authorized.

## F-01: RevocationStore lock poisoning — fail-closed

**Component:** `crates/mitra-core/src/permission.rs` — `RevocationStore`

**Defect (pre-fix):** `RevocationStore::is_revoked()` called
`.map(|guard| guard.contains(id)).unwrap_or(false)` on the mutex guard. On lock
poison (a thread panics while holding the `Mutex<HashSet<ReceiptId>>`), the
poison error was swallowed and `false` returned — a revoked consent was treated
as not revoked. Fail-open.

**Fix:** `revoke()`, `is_revoked()`, and `clear()` now return
`MitraResult<()>` / `MitraResult<bool>`, propagating `Mutex` lock poison as
`MitraError::Permission { action: "revocation", reason: "revocation store lock poisoned" }`.
`PermissionGateway::decide()` propagates `is_revoked()?` errors, so an
unavailable revocation store denies rather than authorizes. Fail-closed.

**Signatures changed:**
- `RevocationStore::revoke(&self, id: &ReceiptId) -> MitraResult<()>` (was `-> ()`)
- `RevocationStore::is_revoked(&self, id: &ReceiptId) -> MitraResult<bool>` (was `-> bool`)
- `RevocationStore::clear(&self) -> MitraResult<()>` (was `-> ()`)
- `PermissionGateway::revoke(&self, id: &ReceiptId) -> MitraResult<()>` (was `-> ()`)
- `PermissionGateway::decide` propagates `is_revoked()?`

**Callers updated:** inline unit tests in `permission.rs`, crate-level
`tests/adversarial_security.rs`, workspace-root `tests/adversarial_security.rs`
(superseded by relocation — see TEST_DISCOVERY_REPAIR.md), and
`apps/mitra/src/main.rs` (`cmd_permission_demo`).

**Regression test:** `revocation_poison_fails_closed` in
`crates/mitra-core/src/permission.rs` — poisons the mutex via
`std::panic::catch_unwind` then asserts `store.is_revoked(&ReceiptId(1))`
returns `Err`.

**Error-handling discipline:** No `.unwrap()` / `.expect()` in test code
(workspace lints `unwrap_used = "deny"`, `expect_used = "deny"`). All `Result`
sites use `match Ok(()) => {} / Err(err) => panic!(...)` or
`match Ok(decision) => decision / Err(err) => panic!(...)`.

**Cross-refs:** [[PERMISSION_GATEWAY_FINDINGS]] (PG-07), [[TEST_DISCOVERY_REPAIR]] (F-10 closure)

## Validation

- `cargo fmt --all -- --check`: pass
- `cargo check --workspace`: pass
- `cargo clippy --workspace --all-targets -- -D warnings`: no issues
- `cargo test --workspace`: 49 passed, 0 failed (6 suites)
