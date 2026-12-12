# Task Lifecycle

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a unified task lifecycle for Mitra Automate, consistent with the Phase 02 task lifecycle and cancellation contract. Distinguish task state from individual workflow-step state.

## Task states

| State | Meaning |
|-------|---------|
| CREATED | Task definition persisted; not yet validated |
| VALIDATING | Authorization, resource budget, and trigger being validated |
| AWAITING_APPROVAL | Waiting for human-in-the-loop approval |
| SCHEDULED | Admitted and assigned a scheduled execution time |
| QUEUED | Admitted and waiting in the bounded task queue |
| ADMITTED | Passed resource admission; ready for execution |
| RUNNING | Currently executing |
| PAUSING | In-flight pause requested; steps reaching safe points |
| PAUSED | Suspended; can be resumed |
| RETRY_WAIT | Waiting within retry budget before next attempt |
| COMPLETED | Finished successfully |
| FAILED | Exhausted retries or non-retryable failure |
| CANCEL_REQUESTED | User requested cancellation; in-flight work stopping |
| CANCELLED | Cancellation complete; no further work |
| EXPIRED | Schedule passed without execution; not rescheduled |
| BLOCKED | Waiting on external dependency (connector, network, user) |

## Legal transitions

```mermaid
stateDiagram-v2
    [*] --> CREATED
    CREATED --> VALIDATING : validation started
    VALIDATING --> AWAITING_APPROVAL : approval required
    VALIDATING --> SCHEDULED : approved / auto-admitted
    VALIDATING --> FAILED : validation failed
    AWAITING_APPROVAL --> SCHEDULED : approved
    AWAITING_APPROVAL --> CANCELLED : denied or expired
    SCHEDULED --> QUEUED : execution time reached
    SCHEDULED --> EXPIRED : schedule passed
    SCHEDULED --> CANCEL_REQUESTED : user cancellation
    QUEUED --> ADMITTED : resource admitted
    QUEUED --> CANCEL_REQUESTED : user cancellation
    ADMITTED --> RUNNING : execution started
    ADMITTED --> CANCEL_REQUESTED : user cancellation
    RUNNING --> PAUSING : pause requested
    RUNNING --> RETRY_WAIT : retryable failure
    RUNNING --> COMPLETED : success
    RUNNING --> FAILED : non-retryable failure
    RUNNING --> CANCEL_REQUESTED : user cancellation
    PAUSING --> PAUSED : safe point reached
    PAUSED --> RUNNING : resume
    PAUSED --> CANCEL_REQUESTED : user cancellation
    RETRY_WAIT --> RUNNING : retry after backoff
    RETRY_WAIT --> FAILED : retry budget exhausted
    COMPLETED --> [*] : archived
    FAILED --> [*] : archived
    CANCELLED --> [*] : archived
    EXPIRED --> [*] : archived
    BLOCKED --> QUEUED : dependency resolved
    BLOCKED --> FAILED : dependency timeout
```

## Task ownership

Each task has a single owner: the user who created it. Owner is immutable after creation. Agent-delegated tasks inherit the parent task's owner.

## Creation

1. User submits automation request via voice, UI, or connector event.
2. Automation Gateway creates a CREATED task record with trigger, timezone, idempotency key, permission scope, retry limit, and last outcome.
3. Task is persisted via Task Persistence Adapter (SQLite).

## Validation

1. Validation checks: authorization basis, trigger validity, resource budget, connector credentials, permission scope.
2. If approval required: transition to AWAITING_APPROVAL.
3. If auto-admissible: transition to SCHEDULED.
4. If invalid: transition to FAILED with reason recorded.

## Scheduling

1. Durable Scheduler assigns execution time based on trigger type and recurrence.
2. One-time tasks: single scheduled time.
3. Recurring tasks: schedule computed from recurrence rule; each instance independently tracked.
4. Missed executions handled per missed-run policy (skip, run once on resume, or confirm).

## Admission

1. Resource Admission Controller checks CPU, RAM, disk, network, and concurrency budgets.
2. If admitted: transition to ADMITTED and queue for execution.
3. If denied: transition to QUEUED (wait for resources) or FAILED (permanently over budget).

## Execution

1. Execution Coordinator picks task from queue.
2. Task runs via Workflow Orchestrator (for workflows) or direct execution.
3. Permission Gateway approves consequential actions at execution time.
4. Progress checkpoints persisted via Task Persistence Adapter.

## Completion

1. On success: transition to COMPLETED; outcome recorded; notification delivered.
2. Recurring tasks: next instance scheduled; current instance COMPLETED.

## Failure

1. Non-retryable failure: transition to FAILED; reason and stack recorded.
2. Retryable failure: transition to RETRY_WAIT; bounded backoff; re-queued.
3. Retry budget exhausted: transition to FAILED.

## Retry

1. Retry Manager manages retry attempts with exponential backoff.
2. Max retries defined per task; bounded to prevent unbounded loops.
3. Idempotency key prevents duplicate external effects.

## Cancellation

1. User requests cancellation: transition to CANCEL_REQUESTED.
2. In-flight steps reach safe points and abort.
3. Transition to CANCELLED; no further work.
4. Cancellation does not falsely imply rollback of completed external actions.

## Expiration

1. Schedule passes without execution: transition to EXPIRED.
2. Recurring tasks: missed instance EXPIRED; next instance computed independently.

## Recovery

1. Recovery Manager reconciles durable state after restart, sleep, or failure.
2. RUNNING tasks at crash: reconciled to FAILED or RETRY_WAIT.
3. PAUSED tasks: remain PAUSED; resumable on user action.
4. QUEUED tasks: remain QUEUED; re-admitted on restart.

## Task state vs workflow-step state

Task state describes the overall task lifecycle (CREATED → COMPLETED). Workflow-step state describes individual steps within a multi-step workflow (PENDING → RUNNING → COMPLETED/FAILED). A task can be RUNNING while its workflow steps are in various states. Step-level cancellation does not cancel the parent task unless all steps are cancelled.

## Consistency with Phase 02

This lifecycle reuses Phase 02 task admission, lifecycle and attempts, and cancellation contracts (ADR-0018, ADR-0019, ADR-0020). States CREATED, QUEUED, RUNNING, COMPLETED, FAILED, CANCELLED align with Phase 02. Additional states (AWAITING_APPROVAL, SCHEDULED, ADMITTED, PAUSING, PAUSED, RETRY_WAIT, EXPIRED, BLOCKED) extend Phase 02 for automation-specific needs.

## Mermaid execution sequence

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]
    participant TQ[Task Queue]
    participant RAC[Resource Admission Controller]
    participant EC[Execution Coordinator]
    participant PGW[Permission Gateway]
    participant TP[Task Persistence Adapter]

    User->>AGw: create automation request
    AGw->>TR: persist CREATED task
    TR-->>AGw: task ID
    AGw->>TR: validate authorization + budget
    alt approval required
        AGw->>TR: transition to AWAITING_APPROVAL
        AGw->>User: request approval
        User->>AGw: approve
        AGw->>TR: transition to SCHEDULED
    else auto-admissible
        AGw->>TR: transition to SCHEDULED
    end
    DS->>TQ: queue at scheduled time
    TQ->>RAC: admission check
    RAC-->>TQ: admitted
    TQ->>EC: execute task
    EC->>PGW: approve consequential action
    PGW-->>EC: approved
    EC->>TP: checkpoint state
    EC-->>User: execution complete
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduler architecture.
- [WORKFLOW_ORCHESTRATION.md](WORKFLOW_ORCHESTRATION.md) — multi-step workflows.
- [IDEMPOTENCY.md](IDEMPOTENCY.md) — execution guarantees.
- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — SQLite persistence.