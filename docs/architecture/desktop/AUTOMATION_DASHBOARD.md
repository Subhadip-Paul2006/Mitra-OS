# Automation Dashboard — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, scheduler integration, or automation implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed automation dashboard integrated with Phase 08 automation architecture: active tasks, queued tasks, scheduled tasks, paused tasks, failed tasks, approval requests, task history, cancellation, retry, execution logs. Clearly distinguishes cancellation requests from confirmed cancellation. Does not display a task as completed without verified execution evidence.

## Task states

| State | Meaning | Cancellable | Retryable |
|-------|---------|-------------|-----------|
| Active | Task currently executing | Yes | No |
| Queued | Task waiting to start | Yes | No |
| Scheduled | Task set for future time | Yes | No |
| Paused | Task temporarily suspended | Yes | Yes |
| Failed | Task execution failed | No | Yes |
| Completed | Task verified as executed | No | No |
| Cancel requested | User requested cancellation; not yet confirmed | N/A | No |
| Cancelled | Cancellation confirmed | N/A | No |

## Cancellation semantics

- A cancellation request is distinct from confirmed cancellation.
- "Cancel requested" is shown immediately; "Cancelled" only after the core scheduler confirms.
- A task is never shown as completed without verified execution evidence from the core.

## Dashboard views

| View | Content |
|------|---------|
| Active tasks | Running tasks with progress bars and cancel action |
| Queued tasks | Waiting tasks with cancel action |
| Scheduled tasks | Future-dated automations with edit/cancel action |
| Paused tasks | Suspended tasks with resume/cancel action |
| Failed tasks | Failed tasks with retry/dismiss action |
| Approval requests | Tasks awaiting user approval with approve/deny |
| Task history | Completed/failed/cancelled tasks with logs |

## Approval requests

- Consequential automation actions require explicit user approval (see PRIVACY_PERMISSION_CENTER.md).
- Approval request shows: action, target, consequences, approve/deny buttons.
- Denied actions are logged; not retried silently.

## Execution logs

- Each task has an execution log: start time, end time, steps, result, errors.
- Logs are readable in the dashboard; exportable where technically feasible.
- Logs exclude secrets and health data unless user explicitly includes them.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Phase 08 Automation Architecture](../../automation/INDEX.md) — baseline (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
