# Task lifecycle

**Status: PROPOSED.** This is the authoritative task transition contract. A task ID denotes one user intent. Each retry creates a new **attempt ID** under that task; terminal task states never reopen. [Interactive lifecycle](../visuals/phase-02/task-lifecycle.html).

## State machine

```mermaid
stateDiagram-v2
    [*] --> Created
    Created --> Validating
    Created --> Failed: admission deadline
    Validating --> AwaitingAuthorization: approval needed
    Validating --> Queued: validated
    Validating --> Failed: invalid or timeout
    AwaitingAuthorization --> Queued: scoped approval
    AwaitingAuthorization --> Failed: denied or expired
    Queued --> Running: lease acquired
    Queued --> TimedOut: deadline
    Running --> Waiting: dependency or network
    Waiting --> Queued: ready again
    Waiting --> Failed: dependency failed
    Waiting --> TimedOut: deadline
    Running --> RetryScheduled: safe retry
    RetryScheduled --> Queued: delay elapsed
    RetryScheduled --> Failed: retry budget exhausted
    RetryScheduled --> TimedOut: deadline
    Running --> RecoveryRequired: effect uncertain
    RecoveryRequired --> Queued: reconciled safe
    Created --> Cancelling: cancel
    Validating --> Cancelling: cancel
    AwaitingAuthorization --> Cancelling: cancel
    Queued --> Cancelling: cancel
    Running --> Cancelling: cancel
    Waiting --> Cancelling: cancel
    RetryScheduled --> Cancelling: cancel
    RecoveryRequired --> Cancelling: cancel
    Cancelling --> Cancelled: stopped and reconciled
    Cancelling --> RecoveryRequired: effect uncertain
    Queued --> Failed: admission or deadline failure
    Running --> Succeeded: committed result
    Running --> Failed: final error
    Running --> TimedOut: deadline
    RecoveryRequired --> Failed: outcome reconciled as failure
    RecoveryRequired --> Succeeded: outcome reconciled as success
    Succeeded --> [*]
    Failed --> [*]
    TimedOut --> [*]
    Cancelled --> [*]
```

`Waiting` is a tagged state with dependency/network reason and wake condition. `Cancelling` subsumes cancellation requested and acknowledged; it retains a phase field. `RecoveryRequired` covers an interrupted attempt or uncertain effect. The [earlier overview](../EVENT_AND_TASK_MODEL.md) now points to this authoritative state model.

## Authoritative transition table

Every nonterminal state is journaled on entry and exit; `Created` is committed with the task before admission. Timeout means the global deadline or a shorter state deadline, whichever is earlier. Cancellation is accepted from all nonterminal states; it is recorded before propagation. Recovery scans every nonterminal state after restart.

| State | Entry and allowed exits | State timeout | Cancel and restart rule |
|---|---|---|---|
| Created | Valid envelope persisted; `Validating`, `Cancelling` | Admission deadline → `Failed` | No worker; restart validates anew |
| Validating | Validator owns task; `AwaitingAuthorization`, `Queued`, `Failed`, `Cancelling` | Validation deadline → `Failed` | Restart validation with same ID |
| AwaitingAuthorization | Scoped approval requested; `Queued`, `Failed`, `Cancelling` | Approval expiry → `Failed` | Never infer approval after restart |
| Queued | Authorized and durable, waiting for capacity; `Running`, `Failed`, `Cancelling` | Global deadline → `TimedOut` | Requeue only if policy still valid |
| Running | Fresh attempt lease and resources; `Waiting`, `RetryScheduled`, `RecoveryRequired`, `Succeeded`, `Failed`, `TimedOut`, `Cancelling` | Attempt or global deadline → `TimedOut` or `RecoveryRequired` if effect uncertain | Restart marks attempt interrupted and reconciles |
| Waiting | Tagged dependency/network wait; `Queued`, `Failed`, `TimedOut`, `Cancelling` | Dependency expiry → `Failed` | Re-evaluate wake condition |
| RetryScheduled | Safe failure and finite backoff; `Queued`, `Failed`, `TimedOut`, `Cancelling` | Retry/deadline expiry → `Failed` or `TimedOut` | Persist due time; no duplicate attempt |
| RecoveryRequired | Interrupted/unknown effect; `Queued`, `Succeeded`, `Failed`, `Cancelling` | Reconciliation deadline → remains blocked with alert | Never re-execute effect until proven safe |
| Cancelling | Stop intent persisted; `Cancelled`, `RecoveryRequired` | Stop deadline → forced worker termination then reconcile | Restart completes cleanup; unknown effect stays blocked |
| Succeeded, Failed, TimedOut, Cancelled | Result and audit committed; no exits | None | Duplicate completions ignored and audited |

Only the lifecycle owner may compare-and-swap `(task_id, state_version, attempt_generation)`; stale or invalid transitions are rejected and audited. A cancellation racing a success commits whichever state transition wins, then reconciles external effects; cancellation cannot relabel a committed success as undone. A timed-out effect with unknown outcome enters `RecoveryRequired`, not a falsely certain `TimedOut`. Parent failure cancels unfinished dependent children; a parent completes only after children reach terminal or explicitly recorded unresolved states.

```mermaid
sequenceDiagram
    participant User
    participant Owner as Lifecycle owner
    participant Worker
    participant Store
    User->>Owner: Cancel task
    Owner->>Store: Commit Cancelling with version
    Owner->>Worker: Signal attempt token
    Worker-->>Owner: Stopped or effect uncertain
    Owner->>Store: Commit Cancelled or RecoveryRequired
```

```mermaid
sequenceDiagram
    participant Owner as Lifecycle owner
    participant Store
    participant Worker
    Owner->>Store: Persist safe retry and due time
    Store-->>Owner: Commit
    Owner->>Owner: Wait until due time and capacity
    Owner->>Store: Allocate new attempt generation
    Owner->>Worker: Dispatch with same task ID
    Worker-->>Owner: Outcome with attempt ID
```

```mermaid
flowchart TB
    Child[Child failure] --> Policy{Parent needs child?}
    Policy -->|yes| Cancel[Cancel remaining dependents]
    Policy -->|no| Record[Record partial result]
    Cancel --> Parent[Parent failure or recovery]
    Record --> Parent
```

```mermaid
flowchart TD
    Error[Attempt error] --> Effect{Effect may have committed?}
    Effect -->|yes or unknown| Reconcile[RecoveryRequired]
    Effect -->|no| Retry{Safe and retry budget?}
    Retry -->|yes| Schedule[RetryScheduled]
    Retry -->|no| Fail[Failed]
```

Future acceptance requires exhaustive transition-table tests, duplicate completion, cancellation race, timeout during effect, authorization expiry and parent-child crash tests. See [persistence](PERSISTENCE_AND_RECOVERY.md), [cancellation](CANCELLATION.md) and [ADR-0019](../../decisions/ADR-0019.md).
