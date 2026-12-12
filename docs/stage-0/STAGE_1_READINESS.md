# Minimal MVP Readiness — Loop L

**Status: Stage 0 finding — conditional readiness, documentation only.**
**Execution mode: documentation only.** No MVP slice was implemented.

## Purpose

Define the smallest testable slice that could enter Stage 1 implementation, and state what must be true before implementation authorization is requested. Implementation authorization remains NOT GRANTED; Stage 1 must not begin without explicit owner direction (AGENTS.md).

## What "MVP" means for Mitra OS

The smallest testable slice is the Phase 02 foundation runtime on the target device: a Windows 10/11 x64, 4 GB RAM, no-GPU host. It is not a product; it is a harness proving the Core contracts work:

- task lifecycle state machine with compare-and-swap transitions and attempt generations
- permission gateway (fail-closed, receipt-based, redacted audit)
- emergency stop (global, durable, explicit user restart)
- durable task persistence (SQLite, Phase 04 contract)
- foundation CLI (`mitra foundation-status`, `mitra version`)

Everything else (voice, connectors, coding agent, health, research, desktop UI) stays out of the MVP slice.

## Readiness criteria (all must hold before Stage 1)

| # | Criterion | Evidence source | Stage 0 status |
|---|---|---|---|
| R1 | Toolchain verified on target | WINDOWS_TOOLCHAIN_REPORT.md | VERIFIED (cargo/rustc 1.98.1, MSVC installed, all checks pass) |
| R2 | Repository baseline verified | REPOSITORY_BASELINE.md | VERIFIED (Loop A) |
| R3 | Contradictions CP-01/CP-02/CP-03 reconciled with unambiguous owners | TASK_LIFECYCLE_RECONCILIATION.md, SCHEDULER_OWNERSHIP.md, PERMISSION_GATEWAY_OWNERSHIP.md | RESOLVED as design decisions; unimplemented |
| R4 | Secret authority assigned; DPAPI compatibility untested | SECRET_MANAGEMENT_OWNERSHIP.md | Owner assigned; compatibility FLAG |
| R5 | All 152 ADRs remain PROPOSED; none ratified | ADR_RECONCILIATION.md | CONFIRMED |
| R6 | CI configured; failing only on pre-existing doc links | CI_BASELINE.md | CONFIGURED / FAIL |
| R7 | Security baseline controls documented with statuses | SECURITY_BASELINE.md | 2 PASS, 1 PARTIAL, 11 FLAG |
| R8 | Validation debt identified; Node.js blocker documented | VALIDATION_RECOVERY.md | 3 debts BLOCKED by environment |
| R9 | Graph coverage gap documented | GRAPHIFY_COVERAGE.md | Graph fresh vs HEAD; untracked docs unverified |

## What is NOT ready (blockers for Stage 1 authorization)

1. **No implementation exists.** All lifecycle, gateway, scheduler, and vault code is proposed documentation. The first Stage 1 commit would be implementation — explicitly not authorized now.
2. **Validation debt BLOCKED.** VD-01/VD-02/VD-03 cannot run without Node.js; CI is red on `python scripts/validate_foundation.py` due to pre-existing broken documentation links.
3. **Budgets unbenchmarked.** Resource budgets (core 30–60 MB, idle <100 MB, active <500 MB) have never been measured on target hardware (RESOURCE_BUDGETS.md).
4. **No tests for the reconciliation.** Transition-table, duplicate-completion, cancellation-race, timeout-during-effect, authorization-expiry, and parent-child crash tests (ADR-0019 acceptance) do not exist.

## Smallest testable slice (proposed Stage 1 entry scope)

1. Implement Phase 02 Core task lifecycle in Rust: state machine, CAS transitions, attempt generations, journaled entry/exit (zero new dependencies; unsafe_code=forbid).
2. Implement the Permission Gateway per PERMISSION_MODEL.md with redacted audit.
3. Implement Emergency Stop Controller per ADR-0107.
4. Add unit tests: every transition, duplicate completion, cancellation racing success, timeout during effect → RecoveryRequired, authorization expiry, parent failure cancels children.
5. Measure on target hardware: cold start, idle resident memory, active-task ceiling against 4 GB budget.
6. Update CI: keep windows-latest stable Rust; fix or scope the link validator so CI is green.
7. Documentation: update SUBSYSTEM_BOUNDARIES.md (permission approval owner), OWNERSHIP/registry updates as facts change (AGENTS.md invariant 8).

## Exit criteria for Stage 1 (implementation authorization decision)

The owner decides whether to authorize Stage 1 based on: R1–R9 above, the slice scope, resource measurements on target hardware, and CI green. Until that direction exists, this remains a recommendation, not a plan.

## Cross-references

- docs/stage-0/TASK_LIFECYCLE_RECONCILIATION.md (Loop B)
- docs/stage-0/SCHEDULER_OWNERSHIP.md (Loop C)
- docs/stage-0/PERMISSION_GATEWAY_OWNERSHIP.md (Loop D)
- docs/stage-0/SECRET_MANAGEMENT_OWNERSHIP.md (Loop E)
- docs/stage-0/WINDOWS_TOOLCHAIN_REPORT.md (Loop G)
- docs/stage-0/CI_BASELINE.md (Loop H)
- docs/stage-0/SECURITY_BASELINE.md (Loop K)
