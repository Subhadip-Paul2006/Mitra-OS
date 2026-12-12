# Persistence and Recovery

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design conceptual persistence for Mitra Automate on the Phase 04 SQLite architecture. No migrations are implemented.

## Conceptual tables

| Table | Purpose |
|-------|---------|
| tasks | Task definitions, state, owner, idempotency key, permission scope |
| schedules | One-time and recurrence definitions, time zone, validity window |
| workflow_definitions | Workflow manifests and versions |
| workflow_instances | Running workflow state and checkpoint references |
| execution_attempts | Per-attempt records with outcome and timestamps |
| trigger_subscriptions | Trigger definitions and routing configuration |
| approval_requests | Pending and historical approval decisions |
| notification_records | Notification delivery attempts and status |
| checkpoints | Recovery checkpoints for long-running tasks |
| audit_events | Append-only audit log |

## Data model

```mermaid
erDiagram
    tasks ||--o{ schedules : "has"
    tasks ||--o{ workflow_instances : "runs"
    tasks ||--o{ execution_attempts : "attempts"
    tasks ||--o{ approval_requests : "may require"
    tasks ||--o{ notification_records : "produces"
    tasks ||--o{ checkpoints : "checkpoints"
    tasks ||--o{ audit_events : "records"
    workflow_definitions ||--o{ workflow_instances : "instantiates"
    trigger_subscriptions }o--|| tasks : "triggers"
```

## Atomicity and versioning

- State transition plus audit event commit in one SQLite transaction.
- Schema carries an explicit version column; future migrations are versioned and reversible where feasible.
- Retention: completed and failed records retained per user-configured policy; audit events append-only.

## Recovery

| Record at shutdown | Reconciliation on restart |
|--------------------|---------------------------|
| RUNNING task | Marked FAILED or RETRY_WAIT per retry budget |
| PAUSED task | Remains PAUSED |
| QUEUED task | Remains QUEUED and is re-admitted |
| SCHEDULED task | Recomputed against the current clock |
| Unknown external outcome | Surfaced to the user, never auto-resent |

## Backup and corruption handling

- Backup follows the Phase 04 backup and portability contract.
- Corruption: SQLite integrity check on startup; a corrupt database blocks automation rather than guessing state, and the user is notified.

## Cross-references

- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states.
- [IDEMPOTENCY.md](IDEMPOTENCY.md) — unknown-outcome handling.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — schedule persistence.
- [WINDOWS_BACKGROUND_EXECUTION.md](WINDOWS_BACKGROUND_EXECUTION.md) — restart lifecycle.