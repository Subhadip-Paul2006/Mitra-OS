# Agent Delegation and Multi-Agent Workflows

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define controlled delegation integrated with Phase 03 intelligence. Child agents must not gain permissions beyond the parent task.

## Delegation contract

| Field | Meaning |
|-------|---------|
| Parent task | The delegating task and its owner |
| Child task | A bounded unit of delegated work |
| Delegation scope | Explicit subset of parent scope |
| Tool allowlist | Intersection of parent allowlist and requested tools |
| Permission inheritance | Child permissions are a strict subset of the parent |
| Context isolation | Child receives only the context the parent shares |
| Budget inheritance | Child budget is drawn from the parent budget |
| Result validation | Parent validates child output before trusting it |
| Cancellation propagation | Cancelling the parent cancels all descendants |
| Failure escalation | Child failure surfaces to the parent, never silently |

## Bounds

- Maximum delegation depth is bounded per profile; recursion beyond it is refused.
- Maximum child concurrency is bounded.
- Delegation loops are detected by remembering the ancestor chain.
- Emergency stop propagates to every descendant.

## Multi-agent sequence

```mermaid
sequenceDiagram
    participant Parent[Parent Task]
    participant PGW[Permission Gateway]
    participant Child[Child Task]
    participant Tool[Authorized Tool]

    Parent->>PGW: request delegation with scoped budget
    PGW-->>Parent: delegation approved within parent scope
    Parent->>Child: delegate bounded subtask with isolated context
    Child->>Tool: execute allowed tool
    Tool-->>Child: result
    Child-->>Parent: result for validation
    Parent->>Parent: validate result against intent
    Parent-->>Parent: accept or reject child result
```

## Cross-references

- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — supervision.
- [PERSONAL_AGENT_MODEL.md](PERSONAL_AGENT_MODEL.md) — agent identity.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — budget enforcement.