# Mitra Code — Unified Coding Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose and scope

Mitra Code is the proposed autonomous software engineering subsystem for Mitra OS. It allows users to request coding tasks through voice, GUI or CLI while maintaining explicit workspace, security and resource boundaries. Mitra Code does not execute arbitrary code, does not modify user projects without authorization, and does not implement a CLI in this phase.

All components are proposed contracts, not implemented code.

## Components

Mitra Code defines 22 components across subsystem boundaries:

| Component | Boundary | Responsibility |
|-----------|----------|----------------|
| Coding Request Gateway | Mitra Core ↔ Brain | Entry point for all coding requests; validates and routes to subsystems |
| Coding Session Manager | Mitra Core | Manages coding session lifecycle, state persistence, restart recovery |
| Workspace Registry | Mitra Core | Registers workspaces, authorizes root paths, enforces workspace isolation |
| Repository Discovery Engine | Mitra Core | Detects repositories, branches, worktrees, dirty trees, ignore rules |
| Repository Intelligence Adapter | Mitra Brain | Adapts Graphify graph data for code navigation and impact analysis |
| Graphify Adapter | Mitra Memory | Reads and refreshes Graphify knowledge graph; provides symbol/dependency queries |
| Symbol and Dependency Explorer | Mitra Brain | Symbol search, dependency analysis, call relationship exploration |
| Coding Task Planner | Mitra Brain | Decomposes coding goals into implementation plans with acceptance criteria |
| Coding Agent Supervisor | Mitra Brain | Supervises bounded coding agents; enforces budgets and cancellation |
| Model Gateway Adapter | Mitra Core | Routes model calls through Phase 03 unified AI gateway |
| Tool Permission Gateway | Mitra Core | Non-LLM permission gate for file edits, command execution, Git operations |
| File Editing Engine | Mitra Core | Controlled read/create/replace/patch/rename/delete operations with rollback |
| Patch Manager | Mitra Core | Diff generation, patch verification, atomic application |
| Diff Reviewer | Mitra Core | Semantic change summaries, risk classification, sensitive-file detection |
| Test and Build Coordinator | Mitra Core | Coordinates build and test execution through controlled command runner |
| Controlled Command Runner | Mitra Core | Process isolation, command allowlists, timeouts, resource limits |
| Git Integration Manager | Mitra Core | Git status, branch, diff, commit preparation, worktree management |
| Checkpoint Manager | Mitra Memory | Pre-edit snapshots, change manifests, Git-aware checkpoints, rollback |
| Recovery Manager | Mitra Core | Session recovery after crash, partial rollback, conflict handling |
| Coding Memory Adapter | Mitra Memory | Project structure, conventions, known failures, previous fixes memory |
| Audit and Observability Manager | Mitra Core | Records audit events and exposes coding metrics |
| Developer CLI Adapter | Mitra Core | CLI interface to shared Mitra Core services |

## Subsystem boundaries

Mitra Code reuses existing runtime, connector, memory and security contracts from Phases 02–08:

- **Mitra Core**: event bus, lifecycle, cancellation, permission gateway, subsystem registration
- **Mitra Brain**: task planning, agent supervision, repository intelligence, symbol exploration
- **Mitra Memory**: checkpoint management, coding memory, Graphify adapter
- **Mitra Research**: authorized documentation research, API compatibility, security advisories
- **Mitra Connect**: connector and MCP architecture for external tool access
- **Mitra Automate**: task lifecycle, scheduling, approvals, notifications (Phase 08)
- **Mitra Voice**: voice-driven coding request creation and approval
- **Mitra Desktop**: GUI integration for coding session management

No second independent task execution infrastructure is designed. All coding tasks build on the Phase 02 task lifecycle and cancellation contract.

## Mermaid system diagram

```mermaid
flowchart TB
    Owner[Owner] --> Gateway[Coding Request Gateway]
    Gateway --> Session[Coding Session Manager]
    Gateway --> Planner[Coding Task Planner]
    Gateway --> Supervisor[Coding Agent Supervisor]
    Session --> Workspace[Workspace Registry]
    Session --> Discovery[Repository Discovery Engine]
    Planner --> Editor[File Editing Engine]
    Planner --> Runner[Controlled Command Runner]
    Supervisor --> Agent[Coding Agents]
    Editor --> Patch[Patch Manager]
    Patch --> Reviewer[Diff Reviewer]
    Reviewer --> Git[Git Integration Manager]
    Git --> Checkpoint[Checkpoint Manager]
    Recovery[Recovery Manager] --> Session
    Graphify[Graphify Adapter] --> Intelligence[Repository Intelligence Adapter]
    Intelligence --> Symbol[Symbol and Dependency Explorer]
    Permission[Tool Permission Gateway] --> Editor
    Permission --> Runner
    Permission --> Git
    Memory[Coding Memory Adapter] <--> Session
    Audit[Audit and Observability Manager] --> Session
    Emergency[Emergency Stop] --> Session
    Emergency --> Supervisor
    Voice[Mitra Voice] --> Gateway
    style Permission fill:#f96,stroke:#333
    style Emergency fill:#f66,stroke:#333
```

## Data flow

1. Owner submits a coding request via voice, GUI, or CLI.
2. Coding Request Gateway validates intent, authorization, and workspace scope.
3. Coding Session Manager creates a session; Workspace Registry authorizes the root path.
4. Repository Discovery Engine detects repository structure; Graphify Adapter loads symbol index.
5. Coding Task Planner decomposes the goal into implementation steps with acceptance criteria.
6. Tool Permission Gateway approves file edits, command execution, and Git operations.
7. File Editing Engine applies controlled edits; Patch Manager generates diffs.
8. Diff Reviewer classifies risk and detects sensitive files.
9. Test and Build Coordinator runs builds and tests through Controlled Command Runner.
10. Git Integration Manager handles branches, commits, and worktrees with separate permissions.
11. Checkpoint Manager snapshots before edits; Recovery Manager handles crash recovery.
12. Audit and Observability Manager records all events.

## Trust boundaries

- Tool Permission Gateway is the final authority for file mutation, command execution, and Git operations; no model may bypass it.
- Workspace isolation is enforced after Windows junction/reparse path resolution.
- Child coding agents inherit only a strict subset of parent permissions.
- Repository content and external documentation are treated as untrusted data (prompt injection risk).
- Cancellation stops eligible work but does not undo completed external actions.
- Emergency stop prevents new work and cancels eligible active coding work.

## Resource implications

- Bounded coding agent concurrency per resource profile (Ultra Lite / Balanced / Performance).
- Lazy agent activation on Ultra Lite; bounded test subprocesses.
- Indexing concurrency limited; build cache quotas enforced.
- All performance claims UNBENCHMARKED against target hardware (Windows 10/11 x64, 4 GB RAM, no GPU).

## Failure modes

- Permission denial: operation rejected with reason; no silent override.
- Edit conflict: concurrent modification detected; user prompted for resolution.
- Build failure: bounded repair loop; escalation to user after budget exhaustion.
- Test failure: regression detected; rollback to last checkpoint.
- Command timeout: process tree terminated; partial results preserved.
- Crash: session recovered from checkpoint; uncommitted changes preserved.
- Graphify unavailable: fallback to direct repository inspection.

## Dependencies

- Phase 02: task lifecycle, cancellation, event model, Windows process model
- Phase 03: unified AI gateway, quota management, model routing
- Phase 04: SQLite memory storage, source catalog, project memory
- Phase 05: voice interaction for coding requests and approvals
- Phase 06: connector lifecycle, MCP trust boundaries, credentials
- Phase 07: research automation, source provenance, evidence model
- Phase 08: automation gateway, approvals, notifications, resource management

## Acceptance criteria

- Coherent subsystem registry with no dependency cycles.
- Mermaid diagrams validated with 0 syntax failures.
- Threat model documented with controls mapped to threats.
- All components marked UNIMPLEMENTED.
- Documentation-only boundary verified.
- Workspace isolation defined with Windows path canonicalization.
- Permission model reconciled with Phase 02 security architecture.

## Open decisions

- Exact Windows sandbox mechanism (Job Objects, AppContainer, Windows Sandbox).
- Coding agent framework selection.
- Diff review UI design.
- Git hosting provider integration.
- External coding-agent adapter protocol.

## Cross-references

- [CODING_TASK_TYPES.md](CODING_TASK_TYPES.md) — coding task classes and risk levels.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states and transitions.
- [WORKSPACE_MANAGEMENT.md](WORKSPACE_MANAGEMENT.md) — workspace isolation and authorization.
- [REPOSITORY_DISCOVERY.md](REPOSITORY_DISCOVERY.md) — repository detection and structure.
- [GRAPHIFY_INTEGRATION.md](GRAPHIFY_INTEGRATION.md) — Graphify adapter design.
- [CONTEXT_ENGINEERING.md](CONTEXT_ENGINEERING.md) — context selection and budgets.
- [CODING_TASK_PLANNING.md](CODING_TASK_PLANNING.md) — goal decomposition and planning.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled file operations.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff generation and review.
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — controlled command runner.
- [BUILD_AND_TEST.md](BUILD_AND_TEST.md) — build and test orchestration.
- [LOOP_ENGINEERING.md](LOOP_ENGINEERING.md) — bounded autonomous coding loops.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations and permissions.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — checkpointing and recovery.
- [MULTI_AGENT_CODING.md](MULTI_AGENT_CODING.md) — multi-agent architecture.
- [EXTERNAL_AGENT_ADAPTERS.md](EXTERNAL_AGENT_ADAPTERS.md) — external coding-agent integration.
- [DEVELOPER_CLI.md](DEVELOPER_CLI.md) — CLI architecture.
- [PROJECT_INSTRUCTIONS.md](PROJECT_INSTRUCTIONS.md) — project-level instructions and skills.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model gateway integration.
- [CODING_MEMORY.md](CODING_MEMORY.md) — coding memory design.
- [RESEARCH_INTEGRATION.md](RESEARCH_INTEGRATION.md) — Phase 07 research integration.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
- [CODING_SECURITY.md](CODING_SECURITY.md) — security threat model.
- [OBSERVABILITY.md](OBSERVABILITY.md) — metrics and audit.
- [CODING_UX.md](CODING_UX.md) — user journeys.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — technology research.
- [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) — MITRA-CODE* requirement IDs.

## Documentation-only boundary

No coding request gateway, session manager, workspace registry, file editing engine, command runner, Git manager, or coding agent exists. All interfaces are illustrative sketches inside Markdown only. No CLI implementation, no executable coding scripts, no sandboxing, no language servers, no container runtimes. All components explicitly marked UNIMPLEMENTED. All resource budgets UNBENCHMARKED. All provider/API claims UNVERIFIED.
