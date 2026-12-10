# Cancellation and emergency stop

**Status: PROPOSED.** Cancellation is a monotonic request to stop future work; it does not reverse completed effects. The future `mitra stop [task-id|all]`, voice stop commands and background pause map to distinct scopes. [Lifecycle](TASK_LIFECYCLE.md) owns state changes.

| Scope | Behavior |
|---|---|
| Task | Cancel one task and unfinished children |
| Parent | Cancel descendants, retain committed effects |
| Subsystem pause | Reject new work for that capability; safe running work may finish |
| Global pause | Stop new nonessential admission, retain local status/cancel controls |
| Emergency stop | Close effectful admission, cancel active trees, terminate unresponsive workers |
| Graceful shutdown | Drain or cancel by deadline, persist state, close process |

```mermaid
flowchart TB
    Root[Emergency stop owner] --> TaskA[Task A token]
    Root --> TaskB[Task B token]
    TaskA --> ChildA[Child A token]
    TaskA --> ChildB[Child B token]
    TaskB --> Worker[Worker process lease]
```

Hierarchical tokens are a candidate, including Tokio-util `CancellationToken` if that runtime is selected; it is not yet a dependency. Propagation is immediate intent, while worker acknowledgment has a bounded deadline. Essential exemptions are local stop controls, status display and durable reconciliation only; they may not initiate new external effects.

```mermaid
sequenceDiagram
    actor User
    participant Core
    participant Store
    participant Worker
    User->>Core: Emergency stop
    Core->>Store: Persist stop epoch
    Core->>Core: Close effectful admission
    Core->>Worker: Propagate cancellation
    alt Cooperative stop
        Worker-->>Core: Acknowledge and release
    else Deadline exceeded
        Core->>Worker: Terminate owned process tree
    end
    Core->>Store: Reconcile uncertain effects
    Core-->>User: Report stopped and unresolved
```

```mermaid
flowchart TD
    Signal[Cancel signal] --> Ack{Worker acknowledges?}
    Ack -->|yes| Release[Release resources]
    Ack -->|no, before deadline| Wait[Bounded wait]
    Wait --> Ack
    Ack -->|no, deadline| Kill[Terminate owned process]
    Kill --> Reconcile[Reconcile side effects]
    Release --> Reconcile
```

Windows Job Objects are a candidate for owned subprocess trees; validate breakaway behavior and permissions on target Windows versions. Network requests, browser sessions and audio pipelines need explicit abort handles. Forced termination never proves that a remote effect was undone.

```mermaid
flowchart TD
    Stop[Stop requested] --> Submitted{External request submitted?}
    Submitted -->|no| Cancel[Cancel before effect]
    Submitted -->|yes| Known{Outcome known?}
    Known -->|success| Record[Record committed effect]
    Known -->|failure| Fail[Record failed effect]
    Known -->|unknown| Hold[RecoveryRequired; reconcile]
```

Future acceptance requires stop under queue saturation, nested child trees, noncooperative worker, browser/process cleanup, audio interruption, network timeout and unknown external outcome tests. See [security](RUNTIME_SECURITY.md), [recovery](PERSISTENCE_AND_RECOVERY.md) and [ADR-0020](../../decisions/ADR-0020.md).
