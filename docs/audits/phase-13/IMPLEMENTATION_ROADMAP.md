# Implementation Roadmap — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Purpose

Staged roadmap from the current documentation-only state to controlled implementation. Each stage has gates, dependencies, exit criteria and rollback points. No stage is authorized until the owner gives direction. Nothing here is implemented.

## Stage 0 — Foundation hardening (documentation → buildable foundation)

**Goal:** Make the repository buildable, verifiable and auditable on Windows before any feature work.

**Activities:**
- Owner ratifies/declines ADRs (all 152 PROPOSED); create supersession chains for ADR-0027/ADR-0074 and ADR-0107/Phase 02 cancellation
- Amend `SUBSYSTEM_BOUNDARIES.md`: name Core as permission-gate owner (SO-04)
- Approve `SUBSYSTEM_OWNERSHIP_MATRIX.md` as canonical ownership reference
- Verify MSVC toolchain on Windows 10/11 x64 4 GB target hardware
- `cargo build`, `cargo check --all-targets`, Clippy, tests on full workspace (zero warnings under workspace lint config)
- Run remote Windows CI (structurally present, never executed)
- Clear validation debt: Archify HTML generation, Mermaid CLI validation, Graphify refresh (VD-01–VD-03); verify graph includes Phase 03–12 docs
- Add automated assertion: no raw secrets in logs or graph output

**Dependencies:** Owner direction; environment authorization for `node`/`graphify` to clear VD-01–VD-03.

**Exit criteria:** Clean MSVC build; CI green; validation debt unblocked; ADRs ratified or declined; ownership matrix approved.

**Rollback:** Return to documentation-only; no code ships.

## Stage 1 — Nonclinical foundation prototype (Core + CLI only)

**Goal:** Implement and adversarially review the smallest effectful surface: task lifecycle, cancellation, permission gate, storage contract, CLI notes/reminders skeleton.

**Activities:**
- Implement Core task lifecycle (12-state machine) + bounded work queue + resource admission
- Implement independent permission gate: fail-closed, receipt-based, model cannot self-authorize
- Implement SQLite durable storage contract + schema versioning
- Implement CLI `version`, `foundation-status`, nonclinical notes/reminders skeleton
- Unit-test gate rejection of unknown policies; test task lifecycle transitions
- Security review of gate, IPC surface, credential-store abstraction
- Benchmark on 4 GB Windows device against `RESOURCE_BUDGETS.md`

**Dependencies:** Stage 0 complete.

**Exit criteria:** Stage 0 exit criteria met; gate and lifecycle unit-tested and security-reviewed; 4 GB benchmarks recorded (not claimed as compatible until measured).

**Rollback:** Revert Stage 1 code; repository returns to Stage 0 state.

## Stage 2 — Controlled expansion (gated by Stage 1 security review)

**Goal:** Add one capability at a time, each with its own security review and 4 GB benchmark.

**Candidate order (not committed):**
1. Brain model gateway contract + provider-agnostic routing (no provider execution yet)
2. Memory admission pipeline + retrieval (general memory; health memory excluded)
3. Voice pipeline stub (engine selection first; offline feasibility measured)
4. Connectors/OAuth (provider selected first; credential store single-owner)
5. Automation scheduler (ownership resolved per SO-02/SO-11)
6. Desktop GUI (framework selected first; accessibility planned)
7. Health capability — only after independent clinical, legal and security review (NO-GO until then)

**Gate per capability:** security review + 4 GB benchmark + owner go/no-go.

**Exit criteria:** Each added capability has a security review, recorded benchmark, and owner approval.

**Rollback:** Per capability: revert the capability's code; repository returns to prior stage.

## Stage 3 — Distribution preparation

**Goal:** Installer, signing, updates, rollback, accessibility.

**Activities:**
- Select installer format (MSIX/MSI/WiX/portable)
- Code signing and update signing
- Installer/uninstaller tested on Windows 10/11 x64
- Accessibility verification
- Update flow with rollback tested

**Dependencies:** Stages 0–2 complete for included capabilities.

**Exit criteria:** Signed installer builds; update/rollback verified; accessibility tested.

**Rollback:** Unsigned/unsigned-distribution artifacts not released.

## Decision points (owner direction required)

- DP-1: Authorize Stage 0 work (build verification, CI, validation-debt clearance)
- DP-2: Authorize Stage 1 prototype implementation
- DP-3: Per capability in Stage 2 — approve addition
- DP-4: Authorize health capability — only after CSF reviews (currently NO-GO)
- DP-5: Authorize distribution (Stage 3)

## Relationship to Phase 13 decision

This audit concludes NO-GO for implementation today. Stages 0–1 are the minimum path to a revisitable go/no-go decision; they do not implement Mitra OS features beyond the foundation prototype described in `MVP_SCOPE.md`.
