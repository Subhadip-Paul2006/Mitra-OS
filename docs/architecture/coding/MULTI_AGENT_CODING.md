# Multi-Agent Coding

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design specialized agent roles for Mitra Code: Repository Analyst, Implementation Planner, Coding Agent, Test Engineer, Security Reviewer, Documentation Reviewer, Integration Reviewer. Define parent-child task ownership, scoped delegation, shared workspace rules, file ownership, parallel edit conflict avoidance, budget inheritance, result validation, and cancellation propagation.

## Agent roles

| Role | Responsibility | May mutate files |
|------|---------------|------------------|
| Repository Analyst | Inspect repository, discover structure, find symbols | No |
| Implementation Planner | Decompose goals into implementation plans | No |
| Coding Agent | Apply controlled file edits | Yes (bounded) |
| Test Engineer | Write and run tests | Yes (test files only) |
| Security Reviewer | Review for security issues | No |
| Documentation Reviewer | Review documentation quality | No |
| Integration Reviewer | Review integration with existing code | No |

## Delegation contract

| Field | Meaning |
|-------|---------|
| Parent task | The delegating task and its owner |
| Child task | A bounded unit of delegated work |
| Delegation scope | Explicit subset of parent scope |
| Tool allowlist | Intersection of parent allowlist and requested tools |
| Permission inheritance | Child permissions are a strict subset of parent |
| Context isolation | Child receives only context parent shares |
| Budget inheritance | Child budget drawn from parent budget |
| Result validation | Parent validates child output before trusting |
| Cancellation propagation | Cancelling parent cancels all descendants |
| Failure escalation | Child failure surfaces to parent, never silently |

## Bounds

- Maximum delegation depth bounded per profile (Ultra Lite: 1, Balanced: 2, Performance: 3).
- Recursion beyond maximum depth refused.
- Maximum child concurrency bounded.
- Delegation loops detected by remembering ancestor chain.
- Emergency stop propagates to every descendant.

## Shared workspace rules

- Parallel writes to overlapping files require explicit coordination.
- File ownership tracked per agent.
- Concurrent edit detection prevents lost updates.
- Agents working on different files can operate in parallel.
- Agents working on same file must serialize.

## Multi-agent sequence

```mermaid
sequenceDiagram
    participant Parent[Parent Task]
    participant Permission[Tool Permission Gateway]
    participant Child[Child Agent]
    participant Tool[Authorized Tool]

    Parent->>Permission: request delegation with scoped budget
    Permission-->>Parent: delegation approved within parent scope
    Parent->>Child: delegate bounded subtask with isolated context
    Child->>Tool: execute allowed tool
    Tool-->>Child: result
    Child-->>Parent: result for validation
    Parent->>Parent: validate result against intent
    Parent-->>Parent: accept or reject child result
```

## Cancellation propagation

- Cancelling parent task cancels all child tasks.
- Child tasks reach safe points and abort.
- Completed child work preserved (not rolled back).
- Cancellation propagated recursively through delegation tree.

## Failure escalation

- Child failure surfaces to parent immediately.
- Parent decides: retry child, reassign child, or fail parent task.
- Failures never silently swallowed.
- Escalation recorded in audit log.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — result validation via diff review.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No multi-agent coding system exists. No agent roles, delegation contracts, or cancellation propagation is implemented. All concepts are proposed contracts inside Markdown only.
