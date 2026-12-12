# Windows 10/11 x64 + 4 GB RAM Compatibility Validation — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Target

Windows 10/11 x64, 4 GB RAM, no dedicated GPU. Per AGENTS.md invariant: "Target Windows 10/11 x64 and 4 GB RAM without a dedicated GPU; validate before claiming compatibility."

## Build configuration

- `rust-version = "1.85"` (workspace `Cargo.toml`)
- `edition = "2024"` (workspace `Cargo.toml`)
- Target triple: `x86_64-pc-windows-msvc` (MSVC) or `x86_64-pc-windows-gnu` (MinGW)
- `rusqlite 0.33` with `bundled` feature — compiles SQLite from C source via `cc` crate, no system SQLite required
- `Cargo.lock` committed and pinned

## Runtime dependencies (none mandatory)

Per AGENTS.md: "No mandatory Docker, WSL, Python or Node.js for end users." The codebase uses only:
- Rust toolchain (stable 1.85+)
- Bundled SQLite (compiled from C at build time)

No Docker, WSL, Python, or Node.js is required to build or run.

## Memory profile

No dynamic allocation beyond standard library collections. The `Logger` uses a bounded `Vec<LogEvent>` capped at `MAX_EVENTS` (10,000 entries) with FIFO eviction. `CancellationToken` uses a single `AtomicU8`. `PermissionGateway` receipts are bounded by caller usage. Estimated steady-state memory footprint is well under 100 MB, comfortably within the 4 GB RAM target.

## Validation approach

1. Build on `x86_64-pc-windows-msvc` target using `cargo build --release`
2. Run `cargo test --workspace` on Windows 10/11 x64
3. Verify no GPU-specific code paths exist (none in source)
4. Verify memory usage stays below 100 MB under test load
5. CI runs on `windows-latest` (`.github/workflows/ci.yml`)

## CI

`.github/workflows/ci.yml` runs on `windows-latest` with stable Rust toolchain, `rustfmt` and `clippy` components, and executes `./scripts/validate.ps1` (fmt/check/clippy/test).

## Status

Compatibility validation procedure is documented. Actual validation runs (build/test on Windows 10/11 hardware with 4 GB RAM measurement) are pending execution on target hardware.
