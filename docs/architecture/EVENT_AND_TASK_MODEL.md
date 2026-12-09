# Event and task model

## Purpose

This is a proposed overview for Mitra Core and Mitra Tasks. The authoritative Phase 02 contracts are the [event bus](runtime/EVENT_BUS.md), [task orchestration](runtime/TASK_ORCHESTRATION.md), [task lifecycle](runtime/TASK_LIFECYCLE.md), [cancellation](runtime/CANCELLATION.md) and [recovery](runtime/PERSISTENCE_AND_RECOVERY.md). No schema or engine is implemented.

```mermaid
flowchart LR
    Intent[Bounded intent] --> Gate[Validate and authorize]
    Gate --> Journal[(Durable task journal)]
    Journal --> Queue[Bounded dispatch]
    Queue --> Worker[Capability worker]
    Worker --> Outcome[Result or uncertain effect]
    Outcome --> Journal
```

```mermaid
sequenceDiagram
    actor Owner
    participant Desktop as Mitra Desktop
    participant Core as Mitra Core
    participant Gate as Permission gate
    participant Tasks as Mitra Tasks
    Owner->>Desktop: Request action
    Desktop->>Core: Submit bounded intent
    Core->>Gate: Check capability and target
    alt authorized
        Gate-->>Core: Scoped receipt
        Core->>Tasks: Persist and queue job
        Tasks-->>Desktop: Status event
    else denied or unknown
        Gate-->>Core: Deny
        Core-->>Desktop: Explain refusal
    end
```

Cancellation is monotonic and propagates to child work. A global emergency signal rejects new effectful work and stops eligible jobs. Crash recovery reconciles interrupted attempts; retries create new attempts under the same task ID and must not repeat a consequential effect without proof. Terminal tasks do not reopen. System clock changes, DST and missed runs are addressed in [automation lifecycle](AUTOMATION_LIFECYCLE.md).

Acceptance requires explicit transition ownership, persisted state before external effects, denial tests, cancellation tests, replay tests and bounded queue measurements. The [permission model](../security/PERMISSION_MODEL.md) is authoritative for authorization.
