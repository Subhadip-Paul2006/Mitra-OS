# Phase 09 Coding Architecture Index

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Documents

| # | Document | Key content |
|---|----------|-------------|
| 1 | CODING_ARCHITECTURE.md | 22 components, subsystem boundaries, Mermaid system diagram, data flow, trust boundaries |
| 2 | CODING_TASK_TYPES.md | 15 coding task classes with permissions, risk levels, approval policies |
| 3 | CODING_SESSION_LIFECYCLE.md | 15 session states, legal transitions, persistence, restart recovery |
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

## Subsystem boundaries

- **Mitra Core**: Coding Request Gateway, Coding Session Manager, Workspace Registry, Repository Discovery Engine, Tool Permission Gateway, File Editing Engine, Patch Manager, Diff Reviewer, Test and Build Coordinator, Controlled Command Runner, Git Integration Manager, Recovery Manager, Audit and Observability Manager, Developer CLI Adapter
- **Mitra Brain**: Repository Intelligence Adapter, Symbol and Dependency Explorer, Coding Task Planner, Coding Agent Supervisor, Model Gateway Adapter
- **Mitra Memory**: Graphify Adapter, Checkpoint Manager, Coding Memory Adapter

## Documentation-only boundary

All documents in this directory are proposed architecture contracts only. No Rust source, crate, dependency, CLI, or coding-agent runtime behavior is implemented. All components are explicitly marked UNIMPLEMENTED.

## Cross-references

- [Phase 09 Roadmap](../../roadmap/PHASE_09.md)
- [Phase 09 Handover](../../../handovers/PHASE_09_HANDOVER.md)
- [Phase 09 Visual Index](../../visuals/phase-09/INDEX.md)
- [ADR-0109](../../../decisions/ADR-0109.md)
- [Engineering constitution](../../../../AGENTS.md)