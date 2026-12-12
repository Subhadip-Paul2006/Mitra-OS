# Workflow Orchestration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design multi-step workflow orchestration for Mitra Automate. Supports sequential steps, parallel steps, conditional branches, human approval steps, waiting for external events, retryable steps, non-retryable steps, partial completion, compensation where possible, cancellation, and workflow checkpoints.

## Workflow execution models evaluated

| Model | Strengths | Weaknesses | Verdict |
|-------|-----------|------------|---------|
| DAG-based workflows | Clear dependency graph; parallel execution | Complex cyclic handling | Supported for structured workflows |
| State-machine workflows | Explicit states; clear transitions | Less flexible for dynamic steps | Supported for approval-driven workflows |
| Declarative workflow definitions | Human-readable; versionable | Requires schema design | Proposed; not implemented |

No workflow language is implemented. Conceptual workflow manifests are defined in Markdown only.

## Workflow step types

| Step type | Description |
|-----------|-------------|
| Sequential | Steps execute in order |
| Parallel | Steps execute concurrently; join at barrier |
| Conditional branch | Step executes based on condition |
| Human approval | Step pauses for user approval |
| Wait for external event | Step pauses until event received |
| Retryable step | Step can be retried on failure |
| Non-retryable step | Step fails permanently on error |
| Compensation step | Step reverses a previous step |
| Checkpoint | Step state persisted for recovery |

## Workflow manifest (conceptual)

```yaml
# Conceptual only; not executable
workflow:
  id: "wf-report-generation"
  name: "Generate research report"
  steps:
    - id: "step-1"
      type: "retrieve_sources"
      timeout: 300s
      retry: 3
    - id: "step-2"
      type: "extract_content"
      depends_on: ["step-1"]
    - id: "step-3"
      type: "human_approval"
      depends_on: ["step-2"]
      approver: "user"
    - id: "step-4"
      type: "generate_report"
      depends_on: ["step-3"]
    - id: "step-5"
      type: "send_notification"
      depends_on: ["step-4"]
  on_failure: "compensate"
  on_cancel: "abort_in_flight"
```

## Workflow execution

```mermaid
stateDiagram-v2
    [*] --> PENDING
    PENDING --> RUNNING : step admitted
    RUNNING --> COMPLETED : step success
    RUNNING --> FAILED : step failure
    RUNNING --> WAITING_APPROVAL : human approval needed
    RUNNING --> WAITING_EVENT : external event needed
    WAITING_APPROVAL --> RUNNING : approved
    WAITING_APPROVAL --> FAILED : denied
    WAITING_EVENT --> RUNNING : event received
    FAILED --> RETRY : retryable + budget remaining
    RETRY --> RUNNING : retry
    FAILED --> COMPENSATING : compensation required
    COMPENSATING --> COMPLETED : compensation done
    COMPENSATING --> FAILED : compensation failed
    COMPLETED --> [*] : workflow complete
    FAILED --> [*] : workflow failed
```

## Checkpoints

Workflow checkpoints persist step state via Task Persistence Adapter (SQLite). On recovery:
- Completed steps: not re-executed.
- In-flight steps: reconciled to FAILED or RETRY_WAIT.
- Waiting steps: remain waiting; resumable on user action or event.

## Cancellation

User cancellation aborts in-flight steps at safe points. Completed steps are not rolled back. Compensation steps may reverse completed external actions where supported.

## Partial completion

Workflow can partially complete: some steps completed, others failed or cancelled. Partial results are preserved and visible to the user.

## Mermaid workflow execution sequence

```mermaid
sequenceDiagram
    participant User as User
    participant WO[Workflow Orchestrator]
    participant PGW[Permission Gateway]
    participant AM[Approval Manager]
    participant TP[Task Persistence Adapter]

    User->>WO: start workflow
    WO->>WO: step 1 (retrieve sources)
    WO-->>WO: step 1 complete
    WO->>WO: step 2 (extract content)
    WO-->>WO: step 2 complete
    WO->>WO: step 3 (human approval)
    WO->>AM: request approval
    AM->>User: approval request
    User->>AM: approve
    AM-->>WO: approved
    WO->>PGW: approve external action
    PGW-->>WO: approved
    WO->>WO: step 4 (generate report)
    WO-->>WO: step 4 complete
    WO->>TP: checkpoint workflow state
    WO-->>User: workflow complete
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states vs workflow-step states.
- [IDEMPOTENCY.md](IDEMPOTENCY.md) — execution guarantees and compensation.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval steps.
- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — checkpoint persistence.