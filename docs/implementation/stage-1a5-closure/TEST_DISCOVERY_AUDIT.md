# Cargo Test Discovery Audit

## Workspace Structure

```
D:\Mitra OS\
├── Cargo.toml (workspace: members = ["crates/mitra-core", "apps/mitra"])
├── crates/mitra-core/
│   ├── Cargo.toml (no [[test]] targets)
│   └── src/
│       ├── cancellation.rs (inline #[cfg(test)] tests)
│       ├── config.rs (inline #[cfg(test)] tests)
│       ├── error.rs (no tests)
│       ├── lifecycle.rs (inline #[cfg(test)] tests)
│       ├── logging.rs (inline #[cfg(test)] tests)
│       ├── permission.rs (inline #[cfg(test)] tests)
│       └── lib.rs (inline #[cfg(test)] tests)
│       └── tests/
│           └── adversarial_security.rs (integration test, 9 tests)
├── apps/mitra/
│   ├── Cargo.toml (depends on mitra-core)
│   └── src/
│       └── main.rs (no tests)
└── tests/
    ├── adversarial_security.rs (NOT discovered by Cargo — see below)
    ├── cli_smoke.rs (NOT discovered by Cargo — see below)
    └── foundation_integration.rs (NOT discovered by Cargo — see below)
```

## Test Discovery Results

`cargo test --workspace -- --list` output (4 suites, 38 tests total):

### Suite 1: mitra-core unit tests (src/lib.rs) — 29 tests

All inline `#[cfg(test)]` module tests across cancellation, config, lifecycle, logging, permission, and lib modules. All discovered and executed.

### Suite 2: mitra-core integration test (crates/mitra-core/tests/adversarial_security.rs) — 9 tests

5 original adversarial tests + 4 additional adversarial tests added in this review. All discovered and executed.

### Suite 3: mitra binary unit tests (src/main.rs) — 0 tests

No inline tests in main.rs.

### Suite 4: Doc-tests (mitra_core) — 0 tests

No doc tests.

## Orphaned Test Files (NOT discovered by Cargo)

The following files exist under the workspace-root `tests/` directory but are **not compiled or executed** by `cargo test --workspace`:

| File | Tests | Status |
|------|-------|--------|
| `tests/adversarial_security.rs` | 5 | Orphaned — duplicate of crate-level test file |
| `tests/cli_smoke.rs` | 7 | Orphaned — CLI smoke tests not executed |
| `tests/foundation_integration.rs` | 2 | Orphaned — integration tests not executed |

## Why Root tests/ Files Are Not Discovered

Cargo auto-discovers integration test files only under `<crate_root>/tests/` for each crate member. The workspace root is not a crate with a `Cargo.toml` that has `[[test]]` targets, and Cargo does not auto-discover tests from the workspace-root `tests/` directory. The root `Cargo.toml` defines only `[workspace]` with members — it has no `[package]` section and therefore no implicit test target discovery.

Root-level `tests/` files require either:
1. A `[package]` section in root `Cargo.toml` with explicit `[[test]]` targets, or
2. Moving them into a crate's `tests/` directory.

## Test Count Verification

| Claimed | Actual | Verified |
|---------|--------|----------|
| 29 unit tests | 29 | Pass |
| 5 adversarial tests | 9 (5 original + 4 new) | Pass |
| CLI smoke tests (claimed in Stage 1A summary) | 0 executed | **Misleading** — orphaned |
| Foundation integration tests (claimed in Stage 1A summary) | 0 executed | **Misleading** — orphaned |

The Stage 1A implementation summary claimed "29 tests passed (3 suites)" and "CLI smoke tests PASS". This is partially inaccurate: 29 unit tests did pass, but CLI smoke tests and foundation integration tests do not execute because they are orphaned in the root `tests/` directory.

## Recommendations

1. **Relocate orphaned tests** into `crates/mitra-core/tests/` or `apps/mitra/tests/` where Cargo will discover them, OR
2. **Register explicit `[[test]]` targets** in a crate `Cargo.toml`, OR
3. **Add `[package]` to root `Cargo.toml`** with explicit test targets (not recommended — root is workspace-only).

Do not delete orphaned test files — they contain valid test coverage that should be preserved.

## Cross-References

- [ADVERSARIAL_TEST_RESULTS.md](./ADVERSARY_TEST_RESULTS.md) — All 9 adversarial tests
- [SECURITY_FINDINGS_REGISTER.md](./SECURITY_FINDINGS_REGISTER.md) — Finding F-02 (orphaned tests)