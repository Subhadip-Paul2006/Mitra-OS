# Task orchestration

**Status: PROPOSED.** Unifies voice, CLI, scheduled, connector, research, code, system and monitoring work. Deterministic commands do not require AI. [Interactive workflow](../visuals/phase-02/task-orchestration.html).

| Owner | Responsibility |
|---|---|
| Admission | Schema, quota, deadline, capability and resource checks |
| Planner | Bounded dependency graph; deterministic route first |
| Permission gateway | Independent action and target authorization |
| Dispatcher | Fairness, attempt allocation and worker lease |
| Worker | Capability execution, cancel and progress |
| Supervisor | Deadline, liveness, child propagation and finalization |
| Result handler | Durable result and notification intent |
| Recovery coordinator | Interrupted and uncertain reconciliation |

A task envelope has `task_id`, optional `parent_task_id`, `correlation_id`, type, origin, fixed priority class, capability, typed bounded constraints, authorization receipt reference, creation and deadline, finite retry policy, cancellation scope ID, resource estimate, durability class and current state. Each attempt has its own ID, lease generation and idempotency key. Credentials stay in a secret store.

```mermaid
flowchart LR
    Input[Intent] --> Validate[Validate]
    Validate --> Plan[Bounded plan]
    Plan --> Gate{Permission gate}
    Gate -->|allow| Admit[Resource admission]
    Admit --> Journal[(Persist intent)]
    Journal --> Dispatch[Dispatch attempt]
    Dispatch --> Result[Result and notification]
```

```mermaid
flowchart TD
    New[New task] --> Valid{Valid and in scope?}
    Valid -->|no| Deny[Reject]
    Valid -->|yes| Auth{Authorization current?}
    Auth -->|no| Await[Await user or deny]
    Auth -->|yes| Budget{Capacity and deadline?}
    Budget -->|no| Busy[Queue bounded or reject]
    Budget -->|yes| Persist[Persist and admit]
```

```mermaid
flowchart TB
    Parent[Parent task and cancellation scope] --> ChildA[Child A]
    Parent --> ChildB[Child B]
    ChildA --> Join[Bounded join]
    ChildB --> Join
    Join --> ParentResult[Parent result]
```

Children inherit the narrower of parent and own permissions, deadline and resource caps. Parent failure cancels unfinished dependent children; committed effects remain recorded. Fan-out and depth are capped. Each child has a distinct task ID and parent link.

```mermaid
flowchart LR
    Request[Intent] --> Rule{Deterministic capability?}
    Rule -->|yes| Direct[Typed command]
    Rule -->|no| Consent{AI allowed and available?}
    Consent -->|yes| Brain[Optional Mitra Brain plan]
    Consent -->|no| Explain[Explain unavailable]
    Brain --> Validate[Validate proposed actions]
    Validate --> Gate[Independent permission gate]
    Direct --> Gate
```

```mermaid
flowchart TD
    Plan[Plan] --> Independent{Independent and within cap?}
    Independent -->|yes| Parallel[Bounded parallel children]
    Independent -->|no| Serial[Sequential children]
    Parallel --> Join[Join with deadline]
    Serial --> Join
    Join --> Final[Durable parent outcome]
```

Worker leases have deadlines and generations; stale completion cannot overwrite a newer attempt. External effects use the [pending-action protocol](PERSISTENCE_AND_RECOVERY.md). No automatic consequential replay. Future acceptance requires offline deterministic commands, fairness, parent failure, stale lease, pressure and permission-expiry tests. See [resources](RESOURCE_MANAGEMENT.md), [security](RUNTIME_SECURITY.md) and [ADR-0018](../../decisions/ADR-0018.md).
