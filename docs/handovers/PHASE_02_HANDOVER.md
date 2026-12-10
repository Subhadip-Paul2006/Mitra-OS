# Phase 02 handover — Mitra Core runtime design

**Date:** 2026-12-09. **Execution mode:** documentation only. **Status: PASS for Phase 02 documentation.** All nine Archify artifacts pass combined schema, delivery, integrity and browser gates in their final receipts. No runtime is implemented. Phase 03 has not begun.

## Objective and documents

Phase 02 specifies Core bootstrap and supervision, typed event routing, task admission and lifecycle, cancellation, 4 GB resource admission, Windows process/session topology, local IPC, configuration, subsystem discovery, durable recovery, degraded operation, security, errors and observability. The [runtime index](../architecture/runtime/INDEX.md) links 17 focused contracts, [eight scenarios](../architecture/runtime/EXECUTION_SCENARIOS.md), and the [future implementation contract](../architecture/runtime/IMPLEMENTATION_CONTRACT.md). [Traceability](../requirements/PHASE_02_TRACEABILITY.md) defines 18 stable requirement IDs. Existing [runtime](../architecture/RUNTIME_ARCHITECTURE.md) and [event/task](../architecture/EVENT_AND_TASK_MODEL.md) overviews were aligned with the authoritative Phase 02 lifecycle. [ADRs 0016–0027](../decisions/INDEX.md) remain PROPOSED.

The [Codex quota policy](../governance/QUOTA_POLICY.md) records that strict five-hour-only isolation is unavailable and the owner accepted shared five-hour/weekly use while requesting minimal weekly consumption. This phase used targeted Graphify queries, bounded output and no subagents; no exact token saving was measured.

## Design decisions and inventory

Tokio, SQLite, named pipes, DPAPI and Windows Job Objects are candidates; none was added as a dependency. Core owns execution state and supervision; adapters own capabilities; an independent permission gate owns consequential action decisions. Durable effect intent precedes dispatch. Unknown remote outcomes enter `RecoveryRequired` and never replay blindly. Retry creates a new attempt, not a reopened terminal task. Reserved stop capacity remains available under ordinary queue saturation. All numerical resource targets are **UNBENCHMARKED**.

## Visualization evidence

The [visual index](../architecture/visuals/phase-02/INDEX.md) lists eight interactive Archify architecture views and one scenario explainer, adjacent JSON specifications and receipts. Their source is proposed documentation, not code extraction. The Mermaid parser reported **86 diagrams, 0 syntax failures** across the repository after Phase 02 drafting (17 at baseline; 69 added or changed). Syntax passing does not establish semantic correctness.

Archify 3.3.5 schema, delivery, integrity and browser gates passed for all nine in final `finalize --browser-check` receipts under `../architecture/visuals/phase-02/evidence/*-final/`. Earlier attempts on two views failed with `viewer/temp-cleanup-incomplete` because Chrome did not exit; separate browser retries passed, and final combined reruns subsequently passed. Intermediate failed receipts are retained locally and excluded from publication; final passing receipts are included. Perceptual visual review was not performed.

## Graphify and validation

Initial Graphify graph: **383 nodes, 358 links**. Targeted query `graphify query "runtime event task architecture"` surfaced the existing runtime and task overviews. The final AST-only `scripts/graphify-refresh.ps1` run succeeded with **572 nodes, 658 links, 99 communities**. Query `graphify query "Phase 02 runtime task lifecycle"` surfaced the new runtime index, lifecycle, traceability and handover. `graphify path 'PHASE_02_TRACEABILITY.md' 'TASK_LIFECYCLE.md'` returned a direct reference edge. Refresh warned that 24 unsupported files were skipped, 7 code files yielded no symbols, and community labels changed; no paid semantic extraction was used. `.tools/`, secret and health data remain excluded by the existing ignore policy. No token reduction was measured.

Documentation-only boundary: initial SHA-256 values were `apps/mitra/src/main.rs` `b4e81b965c823a0502e3ff3f99382642b474ac59e448aaf845aae7677886507b`, `crates/mitra-core/src/lib.rs` `4b6e14f2ce32a0cf3d419b93bc6d628d31fe505a1922096ed1565fab0b13b806`, `Cargo.toml` `5ceb5a638c9b6fe304baa43e2514a49d8fda53a7ed28535401966684f97e8016`, and `Cargo.lock` `e45d0da81f96fb38e9f2377387e0b9dfb479dd611ef147bd7ea9f98210e8d65e`. Final hashes matched before publication. The repository had no commit at the design baseline; all owner files were untracked and preserved. Publication on 2026-12-10 uses separate, reviewable commits and a PR targeting `master`.

## Review, security and resources

The separate consistency pass corrected the earlier simplified event/task state model, added missing timeout and failure edges to the lifecycle diagram, and replaced generic Archify component captions. Checks found 18 unique requirement IDs, no broken local links or heading-anchor references, no legacy project naming, and no obvious external tracking script markers in the generated HTML. Threats reviewed: unauthorized IPC, forged events, malicious payloads and model instructions, priority/resource abuse, untrusted registration, helper escalation, sensitive logging, cancellation races and duplicate external effects. Proposed controls are in [runtime security](../architecture/runtime/RUNTIME_SECURITY.md). Open risks: pipe identity and helper isolation need Windows tests; remote-effect reconciliation depends on provider support; 4 GB caps, process-tree termination, storage durability and DPAPI backup remain unmeasured.

## Remaining limitations and next phase

Phase 01 limitations remain: MSVC toolchain verification, remote CI, live Codex subagent loading and live hook loading are unverified. Phase 02 design remains unverified by executable prototypes, 4 GB benchmarks, target-device Windows security tests and an external reviewer. These are future implementation/review dependencies, not claims of completed runtime validation. Architecture readiness is **GO for Phase 03 documentation**; implementation remains **NOT AUTHORIZED**. Recommended Phase 03 scope is AI Intelligence Architecture, Multi-Model Gateway, Free-Tier Routing and Context Management. Do not begin it automatically.
