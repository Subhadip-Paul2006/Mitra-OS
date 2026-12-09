# Mitra Tasks automation lifecycle

## Purpose

This proposed lifecycle covers local reminders, recurring jobs and connector-backed workflows. No scheduler exists yet. The durable record stores trigger, timezone, idempotency key, permission scope, retry limit and last outcome.

```mermaid
flowchart LR
    Define[Define rule] --> Validate{Valid and authorized?}
    Validate -- No --> Reject[Reject with reason]
    Validate -- Yes --> Persist[Persist rule]
    Persist --> Wait[Wait for trigger]
    Wait --> Due{Due now?}
    Due -- No --> Wait
    Due -- Yes --> Queue[Queue bounded run]
    Queue --> Execute[Execute with cancellation]
    Execute --> Record[Record outcome]
    Record --> Next{Recurring?}
    Next -- Yes --> Wait
    Next -- No --> Done[Complete]
```

Missed-run recovery must distinguish a delayed reminder from an external side effect already performed. Replays need idempotency, finite retries and visible failure. A timezone or DST ambiguity requires an explicit scheduling policy. Notification delivery is separate from task completion; failure to notify must remain observable. The permission gate rechecks consequential external actions at execution time.

Acceptance requires tests for restart, sleep/resume, clock jumps, DST, duplicate triggers, cancellation, queue pressure and network loss. See [event model](EVENT_AND_TASK_MODEL.md), [offline sync](../connectors/OFFLINE_SYNC.md) and [permission model](../security/PERMISSION_MODEL.md).
