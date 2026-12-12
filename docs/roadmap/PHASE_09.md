# Phase 09 Roadmap — Coding Agent Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Overview

Phase 09 defines the Mitra Code subsystem: autonomous coding agents, developer CLI, repository intelligence, controlled code editing, build/test orchestration, bounded coding loops, multi-agent coding, external agent adapters, model routing, coding memory, research integration, resource management, security threat model, observability, UX, technology feasibility, and execution scenarios — all as proposed architecture documentation.

All Phase 09 artifacts are documentation only. No implementation is authorized without owner direction.

## Scope

The coding subsystem includes 22 components across these boundaries:

- **Mitra Core**: Coding Request Gateway, Coding Session Manager, Workspace Registry, Repository Discovery Engine, Tool Permission Gateway, File Editing Engine, Patch Manager, Diff Reviewer, Test and Build Coordinator, Controlled Command Runner, Git Integration Manager, Recovery Manager, Audit and Observability Manager, Developer CLI Adapter
- **Mitra Brain**: Repository Intelligence Adapter, Symbol and Dependency Explorer, Coding Task Planner, Coding Agent Supervisor, Model Gateway Adapter
- **Mitra Memory**: Graphify Adapter, Checkpoint Manager, Coding Memory Adapter

## Key constraints

- Zero cost: no paid inference, no quota evasion
- Documentation-only boundary: no Rust source, Cargo changes, crates, or runtime dependencies
- No commit, push, publish, or start Phase 03 without owner direction
- A non-LLM permission gate must authorize consequential actions
- Consequential actions (file edits, commits, pushes) require interactive approval
- Windows 10/11 x64, 4 GB RAM, no dedicated GPU target
- No mandatory Docker, WSL, Python, or Node.js for end users
- All resource budgets UNBENCHMARKED
- All provider/API claims UNVERIFIED

## Deliverables

### Coding documents (30)

All under `docs/architecture/coding/`:

| # | Document | Key content |
|---|----------|-------------|
| 1 | CODING_ARCHITECTURE.md | 22 components, subsystem boundaries, Mermaid system diagram, data flow, trust boundaries |
| 2 | CODING_TASK_TYPES.md | 15 coding task classes with permissions, risk levels, approval policies |
| 3 | CODING_SESSION_LIFECYCLE.md | session states, legal transitions, persistence, restart recovery |
| 4 | WORKSPACE_MANAGEMENT.md | workspace registration, root path authorization, Windows path canonicalization |
| 5 | REPOSITORY_DISCOVERY.md | repository detection, multi-repo, nested repos, worktrees, branch detection |
| 6 | GRAPHIFY_INTEGRATION.md | Graphify adapter, initial indexing, incremental refresh, fallback mode |
| 7 | CONTEXT_ENGINEERING.md | context sources, token budgets, compression, source provenance, staleness detection |
| 8 | CODING_TASK_PLANNING.md | planning workflow, acceptance criteria, file impact estimation, approval checkpoints |
| 9 | FILE_EDITING.md | read/create/replace/patch/rename/delete, multi-file transactions, atomic writes |
| 10 | DIFF_REVIEW.md | diff generation, semantic summaries, risk classification, sensitive-file detection |
| 11 | GIT_INTEGRATION.md | Git operations with separated permissions, no automatic push/merge |
| 12 | CHECKPOINTS_AND_ROLLBACK.md | pre-edit snapshots, change manifests, Git-aware checkpoints, file-level rollback |
| 13 | COMMAND_EXECUTION.md | command execution broker, Windows isolation options, allowlist, argument validation |
| 14 | BUILD_AND_TEST.md | build/test adapters for Cargo/rustfmt/clippy/rustc/C/C++/Python/Node.js/TypeScript/Java |
| 15 | LOOP_ENGINEERING.md | bounded autonomous coding loop, failure classification, progress detection |
| 16 | MULTI_AGENT_CODING.md | agent roles, delegation contract, bounds, cancellation propagation |
| 17 | EXTERNAL_AGENT_ADAPTERS.md | provider-neutral adapter design, user authorization required |
| 18 | DEVELOPER_CLI.md | proposed `mitra` CLI commands, exit codes, approval prompts |
| 19 | PROJECT_INSTRUCTIONS.md | project instructions, coding style, precedence order |
| 20 | MODEL_ROUTING.md | task-specific model routing, Phase 03 gateway reuse, quota exhaustion handling |
| 21 | CODING_MEMORY.md | coding memory items, trust levels, source verification, secrets exclusion |
| 22 | RESEARCH_INTEGRATION.md | authorized research topics, citations, research output fields |
| 23 | RESOURCE_MANAGEMENT.md | resource profiles, budget categories, enforcement, Windows 4 GB RAM considerations |
| 24 | CODING_SECURITY.md | permission separation, sensitive-file detection, prompt-injection defense, isolation options |
| 25 | OBSERVABILITY.md | event categories, metrics, logging rules, audit trail |
| 26 | CODING_UX.md | approval prompts, progress reporting, diff review, error messages, session history |
| 27 | TECHNOLOGY_FEASIBILITY.md | evaluation criteria, candidate technologies, platform validation |
| 28 | REQUIREMENTS_TRACEABILITY.md | requirement ID families, traceability matrix |
| 29 | EXECUTION_SCENARIOS.md | end-to-end coding execution scenarios with session state transitions |
| 30 | IMPLEMENTATION_CONTRACT.md | module boundaries, illustrative Rust traits, capability registry contracts |

### Architecture decision records (1)

All under `docs/decisions/`:

- ADR-0109: Mitra Code Technology Adoption Policy — crate/dependency evaluation policy for Phase 09

### Archify visual artifacts (3)

All under `docs/architecture/visuals/phase-09/`:

1. coding-architecture (architecture diagram)
2. coding-session-lifecycle (architecture diagram)
3. execution-scenarios (explainer diagram)

### Index and roadmap updates

- `docs/INDEX.md` — Phase 09 paragraph added
- `docs/decisions/INDEX.md` — ADR-0109 row added
- `docs/roadmap/CURRENT_PHASE.md` — Phase 09 completion paragraph added
- `docs/roadmap/PHASE_09.md` — this file
- `docs/handovers/PHASE_09_HANDOVER.md` — Phase 09 handover
- `docs/architecture/coding/INDEX.md` — coding docs directory index
- `docs/architecture/visuals/phase-09/INDEX.md` — Phase 09 visual index

## Acceptance criteria

- All 30 coding documents exist with documentation-only disclaimers
- ADR-0109 created with PROPOSED status
- All 3 Archify artifacts pass required gates (validate, deliver, check, browser-check where applicable)
- All Mermaid diagrams validated with 0 syntax failures
- Indexes updated for Phase 09
- Graphify refresh run for Phase 09
- PHASE_09_HANDOVER.md created
- No Rust source, Cargo changes, crates, or runtime dependencies added
- No commit or push without owner direction

## Dependencies

- Phase 02: task lifecycle, cancellation, event model
- Phase 03: model gateway, quota management
- Phase 04: SQLite memory storage, source catalog
- Phase 05: voice interaction
- Phase 06: connector lifecycle, registry, credentials
- Phase 07: research automation, source provenance, evidence model
- Phase 08: automation gateway, approvals, notifications, resource management

## Open decisions

- Exact Windows sandbox mechanism (Job Objects, AppContainer, Windows Sandbox).
- Coding agent framework selection.
- Diff review UI design.
- Git hosting provider integration.
- External coding-agent adapter protocol.
- All resource budgets UNBENCHMARKED pending target-device validation.

## Next phase

No next phase defined. Phase 09 remains documentation-only pending owner authorization for implementation.