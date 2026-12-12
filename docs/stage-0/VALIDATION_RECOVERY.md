# Validation Debt Investigation — Loop I

**Status: Stage 0 finding — all three validation debts BLOCKED by environment limitation.**
**Execution mode: documentation/inspection only.** No validator was installed, run against new inputs, or modified.

## Purpose

Investigate the three registered validation debts (VD-01 Archify HTML, VD-02 Mermaid CLI, VD-03 Graphify refresh) and document why each is blocked and what Stage 1 needs to unblock them.

## Source: docs/audits/phase-13/VALIDATION_DEBT_REGISTER.md

All three debts are registered BLOCKED with the same root cause: Node.js tooling is denied in this environment beyond `node --version`.

## Validation debts

| ID | Debt | Tooling | Status | Root cause |
|---|---|---|---|---|
| VD-01 | Archify HTML validation | .tools/archify-sparse/ (pnpm workspace) | BLOCKED | node/pnpm denied; Archify cannot run |
| VD-02 | Mermaid CLI diagram validation | .tools/mermaid-check/ (node project) | BLOCKED | node denied beyond `--version` |
| VD-03 | Graphify graph refresh | scripts/graphify-refresh.ps1 (node-based) | BLOCKED | node denied |

## Evidence collected

- `.tools/archify-sparse/` exists (pnpm-workspace.yaml, pnpm-lock.yaml, archify.zip). Intermediate Archify receipts are gitignored (commit dbaa7ea "chore: ignore intermediate Archify receipts"); passing receipts are retained (commit f0f2062 "docs: retain passing Archify validation receipts"). No current receipt was produced in this session because Archify cannot run.
- `.tools/mermaid-check/` exists (package.json with Mermaid CLI). Mermaid diagrams across docs (including the Phase 02 task lifecycle, scheduler, permission gateway diagrams) cannot be syntax-validated with the CLI.
- `scripts/graphify-refresh.ps1` exists (1.5 KB). Graphify output at graphify-out/ (gitignored) was built from commit d23fc43f, which is the current HEAD, so the graph matches the tracked codebase. Refresh cannot run.
- `tests/foundation/test_hooks.ps1` exists and is referenced by scripts/validate.ps1 but was not reached because the pipeline stops at the failing `python scripts/validate_foundation.py` step (see CI_BASELINE.md).

## Environment limitation

Node.js-based tooling cannot be executed in this environment: `node --version` works; anything beyond is denied. This is an environment constraint, not a repository defect. All three debts share it, so no single debt can be cleared independently.

## What Stage 1 needs

1. Unblock Node.js/pnpm in the build environment (owner decision; no quota evasion or paid fallback).
2. Re-run `.tools/mermaid-check/` against all Mermaid diagrams and fix any syntax failures (acceptance: 0 Mermaid syntax failures per AUTOMATION_ARCHITECTURE.md).
3. Re-run Archify (intermediate receipts may be ignored; retain passing receipts per existing convention).
4. Run `scripts/graphify-refresh.ps1` to refresh graphify-out/ from HEAD after any doc or code change.
5. Re-run `scripts/validate.ps1` end to end, including `python scripts/validate_foundation.py` and `tests/foundation/test_hooks.ps1`, and resolve remaining broken documentation links.

## What can be said now

- Rust-side validation (fmt/check/clippy/test/CLI) passes locally and in CI configuration (CI_BASELINE.md).
- The only CI failure is the foundation link validator on pre-existing documentation links (mostly Phase 03–12 untracked docs; two were in session-created docs/audits/phase-13/INDEX.md and were corrected).
- Graphify-out/ graph matches HEAD (commit d23fc43f) but is stale relative to any change made after that commit; none has been made to tracked code in Stage 0.

## Cross-references

- scripts/validate.ps1 — validation script
- scripts/graphify-refresh.ps1 — graph refresh
- docs/audits/phase-13/VALIDATION_DEBT_REGISTER.md — debt register
- docs/stage-0/CI_BASELINE.md (Loop H) — CI baseline
- docs/stage-0/GRAPHIFY_COVERAGE.md (Loop J) — graph coverage
