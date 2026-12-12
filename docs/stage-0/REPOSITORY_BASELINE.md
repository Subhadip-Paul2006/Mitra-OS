# Repository Baseline — Stage 0

**Project:** Mitra OS  
**Stage:** 0 — Foundation Hardening  
**Execution:** Controlled foundation remediation (documentation, inspection, tests only)  
**Date:** 2026-12-11  
**Branch:** docs/phase-02-runtime-design (local), master exists  
**HEAD:** d23fc43fb8771e19e61af3a2dc46189d49eb0843  
**Remote:** origin https://github.com/Subhadip-Paul2006/Mitra-OS.git

## 1. Mission boundary

Stage 0 is authorized for: repository inspection, git baseline verification, documentation corrections, architecture ownership reconciliation, proposed ADR amendments, build environment inspection, existing Rust workspace validation, safe non-destructive tests, CI workflow documentation/configuration, validation tooling diagnosis, security baseline documentation, readiness reports.

Stage 0 is NOT authorized for: new AI/automation runtime, Windows hardware control, medical features, browser automation, connector integration, autonomous coding, installer implementation, paid APIs, new production dependencies, destructive git operations, automatic commits/pushes, security restriction bypasses.

No commit, push, stage, reset, or clean will be performed without explicit owner authorization.

## 2. Workspace and source inventory

| Path | Purpose | Status |
|---|---|---|
| Cargo.toml | Workspace definition; members crates/mitra-core, apps/mitra; edition 2024; rust-version 1.85; resolver 2; lints unsafe_code=forbid, unwrap_used=deny, expect_used=deny | Present, no dependencies |
| Cargo.lock | version 4; packages mitra (0.1.0), mitra-core (0.1.0); zero external deps | Present, 248 bytes |
| crates/mitra-core/src/lib.rs | PHASE const = 1; foundation_status(); one unit test | Present |
| crates/mitra-core/Cargo.toml | (crates/mitra-core/AGENTS.md: platform-neutral, no runtime, no deps) | Present |
| crates/mitra-core/AGENTS.md | Core scope statement | Present |
| apps/mitra/src/main.rs | CLI: version / foundation-status only; exit codes | Present |
| apps/mitra/Cargo.toml | Depends on mitra-core | Present |
| apps/mitra/AGENTS.md | CLI scope statement | Present |
| AGENTS.md | Engineering constitution; documentation-only execution boundary; invariants | Present |
| .gitignore | Ignores /target/, /.tools/, /graphify-out/, secrets, db, key, onnx, gguf, bin, data, secrets, credentials, health-data, user-data | Present |

No `.rs` runtime service exists. No background agent, permission gate, scheduler, connector, or UI is implemented.

## 3. Git baseline

- HEAD: d23fc43fb8771e19e61af3a2dc46189d49eb0843
- Current branch: docs/phase-02-runtime-design
- Other local branch: master
- Remote: origin (GitHub, Subhadip-Paul2006/Mitra-OS)
- Working tree modified (tracked): docs/INDEX.md, docs/decisions/INDEX.md, docs/roadmap/CURRENT_PHASE.md (Phase 13 index additions)
- Working tree untracked: docs/architecture/* (phases 02–12 docs + visuals), docs/audits/ (Phase 13 audit artifacts incl. this baseline eventually), docs/decisions/ADR-0028..ADR-0152 (all untracked), docs/handovers/PHASE_03..PHASE_13 (+ PHASE_09_AUDIT, PHASE_10/11_VALIDATION_REPORT), docs/roadmap/PHASE_07..PHASE_13
- No staged changes. No stashes.

Note: docs/audits/ is untracked and gitignored? — .gitignore does NOT list docs/audits/, so the Phase 13 audit directory and Stage 0 directory are untracked but not ignored. graphify-out/ IS gitignored.

## 4. Tooling present (not necessarily invocable)

| Tool | Path | Invocable? | Notes |
|---|---|---|---|
| cargo / rustc | — | To be verified (Loop G) | Expected MSVC target |
| validate.ps1 | scripts/validate.ps1 | Present | fmt/check/clippy/test/run/foundation python/hooks |
| graphify-refresh.ps1 | scripts/graphify-refresh.ps1 | Present | Requires graphify CLI |
| validate-mermaid.mjs | scripts/validate-mermaid.mjs | Present | Requires node |
| archify.mjs | .tools/archify-sparse/archify/bin/archify.mjs | Present (13.1 K) | Requires node; denied beyond node --version |
| mermaid node_modules | .tools/mermaid-check/node_modules/mermaid/ | Present | mmdc not invocable (node denied) |
| npm-cache | .tools/npm-cache | Present | |
| validate_foundation.py | scripts/validate_foundation.py | Present (1.7 K) | Python |
| doctor.ps1 | scripts/doctor.ps1 | Present | |
| bootstrap.ps1 | scripts/bootstrap.ps1 | Present | |

## 5. Graph freshness (Loop J input)

- graphify-out/graph.json, graph.html, GRAPH_REPORT.md exist on disk (gitignored).
- GRAPH_REPORT: 3545 nodes · 4266 edges · 382 communities; built from commit `d23fc43f` (= current HEAD).
- Corpus: 789 files · ~5,691,053 words; 24 files unclassified (.toml ×20, (none) ×4).
- graphify-out contains dated snapshot directories: 2026-12-09, 2026-12-10, 2026-12-11.
- Graph hash matches HEAD, but graph coverage of untracked Phase 03–12 documentation must be verified (see docs/stage-0/GRAPHIFY_COVERAGE.md). Matching HEAD hash does NOT equal current documentation coverage.

## 6. Security posture baseline

- PERMISSION_MODEL.md: deterministic gate, fail-closed unknown policy, LLM cannot self-authorize, receipt-based consent; acceptance requires denied-path, replay, expiry, alternate-tool, audit-redaction tests before implementation.
- SECRET_MANAGEMENT.md: no secrets in source/examples/logs/Graphify; DPAPI or equivalent OS-backed storage under user identity; subject to compatibility testing.
- SUBSYSTEM_BOUNDARIES.md: boundary table assigns Core "events, task state, cancellation, resource limits"; permission approval assigned to NO subsystem (CP-03).
- registry/subsystems.toml: 10 PLANNED subsystems (core, brain, voice, code, connect, research, tasks, system, health, desktop); all acyclic dependencies; core responsibility includes "task lifecycle and cancellation".
- No credentials in source (git status shows no .env, no secrets files tracked).

## 7. Open items carried into Stage 0 loops

- Loop B: task lifecycle ownership (Phase 02 Core 12-state vs Phase 08 Tasks 16-state)
- Loop C: scheduler/background-execution ownership (Phases 08/10/12 split)
- Loop D: permission gateway owner unassigned
- Loop E: credential/secret ownership duplicated (Phase 03/06/12 + SECRET_MANAGEMENT.md)
- Loop F: ADR reconciliation — all 152 ADRs PROPOSED, none ratified
- Loop G: Windows toolchain verification (MSVC not yet confirmed)
- Loop H: CI baseline — validate.ps1 exists; no CI run evidence
- Loop I: validation debt VD-01/02/03 BLOCKED (node denied)
- Loop J: graph coverage verification pending
- Loop K: foundation security baseline checklist pending
- Loop L: Stage 1 MVP slice definition pending

## 8. Preservation statement

No file was deleted, reset, cleaned, staged, committed, or pushed during this baseline. All existing work is preserved.
