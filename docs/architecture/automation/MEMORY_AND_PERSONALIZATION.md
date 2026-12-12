# Memory and Personalization

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate with Phase 04 memory architecture. Define automation preferences, standing permissions, agent memory scopes, task history, and sensitive data boundaries.

## Memory model

| Item | Meaning |
|------|---------|
| Automation preferences | User-configured defaults for scheduling and notifications |
| Standing permissions | Revocable, narrow-scope permissions granted by the user |
| Agent memory scopes | Workspace partitions each agent may read and write |
| Task history | Append-only record of task executions |
| Reminder context | Context attached to reminders |
| Notification preferences | Channel, priority, quiet-hours settings |
| Learned suggestions | Cached suggestions that expire; do not expand permissions |
| Sensitive data boundaries | Isolated storage for health, financial, and credential data |
| Retention | User-configured retention per data category |
| Deletion | User-initiated deletion supported for all automation data |

## Rules

- Historical user behavior does not imply permanent consent.
- Memory must not silently expand automation permissions.
- Learned suggestions expire and require re-confirmation before becoming actions.
- Deleting an automation removes its associated memory and audit records per retention policy.

## Cross-references

- [PERSONAL_AGENT_MODEL.md](PERSONAL_AGENT_MODEL.md) — agent memory scope.
- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — observation context.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — standing authorization.
- [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — notification preferences.