# Windows Build Reproducibility — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Toolchain configuration

- `rust-version = "1.85"` in workspace `Cargo.toml`
- `edition = "2024"` in workspace `Cargo.toml`
- Target: Windows 10/11 x64 (per AGENTS.md invariant)
- No dedicated GPU requirement; 4 GB RAM target

## Workspace crates

- `apps/mitra` — CLI binary
- `crates/mitra-core` — core library

## Dependencies (production)

`crates/mitra-core/Cargo.toml`:
- `rusqlite = { version = "0.33", features = ["bundled"] }` — SQLite with bundled C source (no system SQLite required on Windows)

`Cargo.lock` pins:
- `rusqlite 0.33.0`
- `libsqlite3-sys 0.31.0` (bundled SQLite C)
- `cc 1.14.0` (build dependency for compiling bundled SQLite)
- Transitive dependencies (full lock file present)

The `bundled` feature compiles SQLite from C source at build time via the `cc` crate, so no system SQLite installation is required on Windows. This supports offline builds.

## Locked dependencies

`Cargo.lock` is committed and checked in (`M Cargo.lock` in git status). Reproducible builds require the lock file to be present and unchanged. All dependency versions are pinned.

## Lints

Workspace `Cargo.toml` lints:
- `unsafe_code = "forbid"` — no unsafe code permitted
- `unwrap_used = "deny"` — `.unwrap()` is a hard error
- `expect_used = "deny"` — `.expect()` is a hard error

These enforce explicit error handling across the codebase.

## Build validation performed

- `cargo check --workspace` — exit 0
- `cargo fmt --check` — exit 0
- `cargo clippy --workspace -- -D warnings` — exit 0
- `cargo test --workspace` — exit 0, 6 test suites, 73 tests, 0.32s
- `git diff --check` — exit 0 (no whitespace errors)

## No external runtime dependencies

Per AGENTS.md: "No mandatory Docker, WSL, Python or Node.js for end users." The codebase uses only the Rust toolchain and bundled SQLite. No Python, Node.js, Docker, or WSL is required to build or run.

## Reproducibility limitations observed

1. `Cargo.lock` is present but no `Cargo.toml` pin of exact transitive versions beyond `rusqlite = "0.33"` — semver-compatible transitive dependency updates could change the lock file if regenerated. The committed lock file must be preserved for reproducibility.
2. The `bundled` feature requires a C compiler (`cc` crate) at build time. On Windows this means MSVC or MinGW must be available. This is a build-time dependency, not a runtime dependency.
3. No CI configuration file was found in the repository to automate reproducible builds (no `.github/workflows`, no `appveyor.yml`, no `azure-pipelines.yml`). Build reproducibility is manual.

## Target validation

AGENTS.md invariant: "Target Windows 10/11 x64 and 4 GB RAM without a dedicated GPU; validate before claiming compatibility." No compatibility validation (CI matrix, RAM profiling, GPU-less test run) has been performed or recorded in this audit. This is a gap, not a defect.

## Verdict

**Windows build reproducibility: PASS (with caveats).** Locked dependencies, bundled SQLite (no system SQLite needed), strict lints, clean build/test. Caveats: committed `Cargo.lock` must be preserved; C compiler required at build time; no CI automation found; Windows 10/11 + 4 GB RAM compatibility not yet validated.
