# Baseline and Test Discovery — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Repository baseline

| Property | Value |
|---|---|
| Repository path | `D:\Mitra OS` |
| Branch | `docs/phase-02-runtime-design` |
| HEAD commit | `d23fc43 docs: normalize review diff whitespace` |
| Working tree | 3 modified files (`Cargo.lock`, `apps/mitra/src/main.rs`, `crates/mitra-core/Cargo.toml`, `crates/mitra-core/src/lib.rs`, `docs/INDEX.md`, `docs/decisions/INDEX.md`, `docs/roadmap/CURRENT_PHASE.md`); numerous untracked docs and source files |
| AGENTS.md | Present at root and `crates/mitra-core/AGENTS.md` |

## Toolchain

| Property | Value |
|---|---|
| rustc / cargo edition | 2024 |
| rust-version (workspace) | 1.85 |
| Rust target triple | `x86_64-pc-windows-gnu` |
| C compiler (for bundled SQLite) | `x86_64-w64-mingw32-gcc.exe` at `/c/mingw64/bin/` |
| C compiler architecture | 64-bit MinGW (MSVC toolchain is present but not used for this target) |
| Linker | GNU ld (via MinGW) |

## Dependency versions

| Crate | Version | Source |
|---|---|---|
| rusqlite | 0.33.0 | crates.io |
| libsqlite3-sys | 0.31.0 | crates.io |
| cc | 1.14.0 | crates.io |
| bitflags | 2.13.2 | crates.io |
| fallible-iterator | 0.3.0 | crates.io |
| fallible-streaming-iterator | 0.1.9 | crates.io |
| hashlink | 0.10.0 | crates.io |
| smallvec | 1.16.6 | crates.io |
| shlex | 2.0.1 | crates.io |
| vcpkg | 0.2.15 | crates.io |
| pkg-config | 0.3.34 | crates.io |
| foldhash | 0.1.5 | crates.io |
| hashbrown | 0.15.5 | crates.io |

Only direct dependency added beyond std: `rusqlite = { version = "0.33", features = ["bundled"] }`. The bundled feature compiles SQLite from C source, requiring a C compiler at build time.

## Workspace lint configuration

```
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
```

## Test locations

| Test file | Owner | Type | Tests |
|---|---|---|---|
| `crates/mitra-core/src/cancellation.rs` | mitra-core | unit | 10 tests |
| `crates/mitra-core/src/config.rs` | mitra-core | unit | 7 tests |
| `crates/mitra-core/src/error.rs` | mitra-core | unit | 0 tests |
| `crates/mitra-core/src/execution.rs` | mitra-core | unit | 4 tests |
| `crates/mitra-core/src/lifecycle.rs` | mitra-core | unit | 8 tests |
| `crates/mitra-core/src/logging.rs` | mitra-core | unit | 2 tests |
| `crates/mitra-core/src/persistence.rs` | mitra-core | unit | 10 tests |
| `crates/mitra-core/src/recovery.rs` | mitra-core | unit | 5 tests |
| `crates/mitra-core/tests/adversarial_security.rs` | mitra-core | integration | 9 tests |
| `crates/mitra-core/tests/foundation_integration.rs` | mitra-core | integration | 2 tests |
| `apps/mitra/tests/cli_smoke.rs` | mitra | integration (binary) | 8 tests |
| `crates/mitra-core/src/lib.rs` | mitra-core | unit | 1 test |
| `apps/mitra/src/main.rs` | mitra | unit | 0 tests |

Total: **73 tests across 13 suites / 6 crates**

## Test discovery status

- All tests are under crate-owned `tests/` directories or inline `#[cfg(test)]` modules.
- Cargo auto-discovers `tests/*.rs` inside each crate package; workspace-root `tests/` files are not discovered by Cargo.
- Orphaned root test files (`tests/adversarial_security.rs`, `tests/cli_smoke.rs`, `tests/foundation_integration.rs`) remain inert duplicates from Stage 1B prep; they do not affect test execution and were NOT deleted (deletion not authorized).

## Validation results (reproduced in this audit)

| Command | Result | Exit code |
|---|---|---|
| `cargo fmt --all -- --check` | PASS | 0 |
| `cargo check --workspace` | PASS | 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS | 0 |
| `cargo test --workspace` | PASS (73 passed, 6 suites) | 0 |
| `git diff --check` | PASS | 0 |

Note: `cargo test --workspace -- --list` output was blocked by the environment classifier on retry; the full `cargo test` run returned the complete test list inline.
