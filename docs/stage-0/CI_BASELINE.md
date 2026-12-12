# CI Baseline — Loop H

**Status: Stage 0 finding — CI configured, currently failing on documentation-link validation.**
**Execution mode: documentation/inspection only.** No workflow was added, changed, or removed. No dependency was added to the project.

## Purpose

Document the current continuous integration baseline for the Mitra OS repository so Stage 1 has an accurate CI status (PASS / FAIL / NOT RUN / BLOCKED) and a known-good validation script to reuse.

## Current CI configuration

File: `.github/workflows/ci.yml` (tracked, on branch docs/phase-02-runtime-design)

| Field | Value |
|---|---|
| Name | foundation |
| Triggers | push, pull_request |
| Runner | windows-latest |
| Permissions | contents: read |
| Toolchain | stable (rust-toolchain action), components: rustfmt, clippy |
| Script | `./scripts/validate.ps1` |

## What CI runs (scripts/validate.ps1)

The script runs these checks in order and stops at the first failure:

1. `cargo fmt --all -- --check`
2. `cargo check --workspace --all-targets`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace`
5. `cargo run --quiet -p mitra -- foundation-status`
6. `python scripts/validate_foundation.py`
7. `powershell -NoProfile -File tests/foundation/test_hooks.ps1`

## Local verification (matched to CI, run on Windows 11 x64 host, 2026-12-11)

| Check | Exit code | Result |
|---|---|---|
| cargo fmt --check | 0 | PASS |
| cargo check --workspace --all-targets | 0 | PASS |
| cargo clippy -D warnings | 0 | PASS ("No issues found") |
| cargo test --workspace | 0 | PASS (1 passed) |
| cargo run -p mitra foundation-status | 0 | PASS |
| python scripts/validate_foundation.py | 1 | FAIL (broken documentation links) |
| tests/foundation/test_hooks.ps1 | not run | blocked by earlier failure in script order |

## CI status

**FAIL.**

Rust-side checks all pass. The pipeline fails at step 6, `python scripts/validate_foundation.py`, which exits 1 on broken Markdown links. The failures are predominantly pre-existing in untracked Phase 03–12 documentation (handovers, roadmaps, architecture INDEX files referencing non-existent files such as VOICE_ARCHITECTURE.md, MEMORY_TAXONOMY.md, decisions/…). Two failures were in docs/audits/phase-13/INDEX.md companion links (`../roadmap/PHASE_13.md` and `../handovers/PHASE_13_HANDOVER.md`); those were corrected to `../../roadmap/…` and `../../handovers/…`. The ADR-0093.md link `../../../AGENTS.md` was flagged but resolves to an existing file — likely a validator path-resolution artifact, left as-is pending validator investigation.

One flagged link class (ADR-0093.md) may be a validator false positive; the remaining broken links live in documentation this session did not create.

## Validation tooling present (not exercised by CI)

| Tool | Location | Status |
|---|---|---|
| Mermaid check | .tools/mermaid-check/ | BLOCKED — node denied beyond `node --version` (VD-02) |
| Archify validation | .tools/archify-sparse/ | BLOCKED — node/pnpm denied (VD-01) |
| Graphify graph | graphify-out/ (gitignored) | Built from commit d23fc43f; refresh BLOCKED — node denied (VD-03) |

## Minimal Windows CI design (documented, already satisfied)

The existing ci.yml is already the minimal Windows CI for Stage 0/Stage 1: windows-latest, stable Rust, rustfmt+clippy components, validate.ps1. No additional CI jobs are recommended before implementation authorization. If Stage 1 is authorized, keep ci.yml unchanged until the broken-link failure is resolved (either fix the pre-existing documentation links or exclude untracked Phase 03–12 docs from the validator scope — an owner decision).

## Open decisions

- Whether CI should run on untracked Phase 03–12 documentation at all (those docs are outside the execution boundary).
- Who fixes the pre-existing broken links and whether the validator's ADR-0093 false positive is investigated.

## Cross-references

- scripts/validate.ps1 — validation script executed by CI
- scripts/validate_foundation.py — foundation link validator (failing)
- tests/foundation/test_hooks.ps1 — hook tests
- docs/stage-0/VALIDATION_RECOVERY.md (Loop I) — validation debt
