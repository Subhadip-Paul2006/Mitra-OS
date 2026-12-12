# Test Discovery Repair — Stage 1B Prep

## Scope

F-10 only. No production code changed. Stage 1B feature implementation remains not authorized.

## F-10: Root tests/ integration tests orphaned — not executed

**Component:** workspace-root `tests/adversarial_security.rs`,
`tests/cli_smoke.rs`, `tests/foundation_integration.rs`

**Defect:** Cargo only auto-discovers `tests/*.rs` inside individual crate
packages, not under the workspace root. The three root test files were never
compiled or executed. CLI smoke tests (version, foundation-status, config,
lifecycle-demo, permission-demo, cancel-demo, unknown-command, no-args usage)
and the foundation integration / adversarial security coverage did not run.

**Remediation:** Relocated each orphaned file into its owning crate's
`tests/` directory so Cargo discovers it under `cargo test --workspace`:

| Orphaned file | New location | Owner crate |
|---|---|---|
| `tests/adversarial_security.rs` | `crates/mitra-core/tests/adversarial_security.rs` | mitra-core |
| `tests/foundation_integration.rs` | `crates/mitra-core/tests/foundation_integration.rs` | mitra-core |
| `tests/cli_smoke.rs` | `apps/mitra/tests/cli_smoke.rs` | mitra (binary) |

**Changes made to relocated tests:**

1. `crates/mitra-core/tests/adversarial_security.rs` — already present with
   explicit imports (`mitra_core::{...}`) and match/panic error handling. No
   change needed beyond confirming it compiles under `--all-targets`.

2. `crates/mitra-core/tests/foundation_integration.rs` — rewritten with explicit
   imports (`CancellationToken`, `AttemptGeneration`, `StateVersion`,
   `Task`, `TaskId`, `TaskState`, `ActionId`, `PermissionContext`,
   `PermissionGateway`, `ResourceScope`, `RevocationStore`, `RestrictedPolicy`,
   `DenyAllPolicy`). All `.unwrap()` / `.expect()` replaced with match/panic.
   Lifecycle transitions corrected to the valid table path
   (`Created → Validating → Queued → Running → Succeeded`; denial path uses
   `request_cancellation` → `acknowledge_cancellation`). Version assertion
   updated `StateVersion(4)` → `StateVersion(5)` to match the 5-entry journal.

3. `apps/mitra/tests/cli_smoke.rs` — explicit `std::process::Command` usage,
   `CARGO_BIN_EXE_mitra` env var with `target/debug/mitra.exe` fallback,
   `.expect("mitra binary is runnable")` replaced with match/panic. Invokes the
   built `mitra` binary directly.

**Root files left in place:** deletion of the workspace-root copies was blocked
by the permission classifier (relocation authorized, deletion not). Cargo does
not discover root `tests/` files, so they remain inert duplicates.

**Assertions/coverage preserved:** Every original assertion retained; none
weakened. Smoke tests still assert exact CLI output substrings
("deny-by-default", "scope mismatch denied", "revoked consent denied",
"cooperative cancellation safe and idempotent", "Usage: mitra <command>",
etc.).

**Cross-refs:** [[SECURITY_REMEDIATION]], [[VALIDATION_REPORT]], [[F-10 in SECURITY_FINDINGS_REGISTER]]

## Validation

- `cargo test --workspace`: CLI smoke suite (8 tests) and foundation
  integration suite (2 tests) now execute under the `mitra` package and
  `mitra-core` package respectively; 49 passed, 0 failed across 6 suites.
