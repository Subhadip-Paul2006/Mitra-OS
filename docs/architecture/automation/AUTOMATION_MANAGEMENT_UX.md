# Automation Management UX

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define future management interfaces for automation. Every automation has a clear owner and an understandable purpose.

## Future interfaces

| Interface | Action |
|-----------|--------|
| Create automation | Define task, trigger, schedule, permissions |
| Edit automation | Modify schedule, scope, or budget |
| Pause automation | Suspend without deleting |
| Resume automation | Resume a paused automation |
| Delete automation | Remove definition and future instances |
| Review next execution | View scheduled time |
| Review previous executions | View execution history and outcomes |
| View permissions | Inspect granted scopes and standing authorization |
| Change notification channels | Select channels, priority, quiet hours |
| View pending approvals | See approval requests awaiting decision |
| Inspect agent activity | Review observation and action history |
| Stop all agents | Emergency stop across all agents |
| Export automation history | Export audit and execution records |

## User journey

```mermaid
journey
    title Automation lifecycle management
    section Setup
      Create automation : User: Define task and schedule
      Approve permissions : User: Review and authorize
    section Operation
      Execute : System: Run within budget
      Notify : System: Deliver result notification
    section Review
      Inspect history : User: Review executions
      Pause or edit : User: Adjust or suspend
    section Teardown
      Revoke or delete : User: Remove automation
```

## Cross-references

- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — pending approvals.
- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — execution history.
- [OBSERVABILITY.md](OBSERVABILITY.md) — metrics and audit.
- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — agent activity.