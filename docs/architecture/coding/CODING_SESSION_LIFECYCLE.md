# Coding Session Lifecycle

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design the coding session lifecycle for Mitra Code. Session states reconcile with the Phase 02 task lifecycle and Phase 08 automation lifecycle. Session persistence, restart recovery, expiration, and cleanup are defined.

## Session states

| State | Meaning |
|-------|---------|
| CREATED | Session record persisted; workspace not yet authorized |
| SCOPING | Workspace and repository being discovered and validated |
| AWAITING_APPROVAL | Plan requires human approval before execution |
| PLANNING | Goal decomposition and implementation plan being generated |
| READY | Plan approved; ready for execution |
| EXECUTING | Coding agent actively editing files or running commands |
| VALIDATING | Builds and tests running to validate changes |
| REPAIRING | Bounded repair loop addressing failures |
| REVIEWING | Diff review and user approval of changes |
| COMPLETED | Session finished successfully |
| PARTIAL | Completed with some objectives unmet; results preserved |
| FAILED | Session failed irrecoverably |
| CANCEL_REQUESTED | User requested cancellation; in-flight work stopping |
| CANCELLED | Cancellation complete; no further work |
| BLOCKED | Waiting on external dependency (approval, network, user input) |

## Legal transitions

```mermaid
stateDiagram-v2
    [*] --> CREATED
    CREATED --> SCOPING : workspace authorization started
    SCOPING --> PLANNING : workspace validated
    SCOPING --> FAILED : workspace invalid
    SCOPING --> BLOCKED : dependency unavailable
    BLOCKED --> SCOPING : dependency resolved
    PLANNING --> AWAITING_APPROVAL : plan requires approval
    PLANNING --> READY : plan auto-approved (Level 0-1)
    AWAITING_APPROVAL --> READY : user approved plan
    AWAITING_APPROVAL --> CANCELLED : user denied plan
    READY --> EXECUTING : execution started
    EXECUTING --> VALIDATING : edits complete
    EXECUTING --> BLOCKED : waiting on external dependency
    EXECUTING --> CANCEL_REQUESTED : user cancellation
    EXECUTING --> FAILED : unrecoverable error
    BLOCKED --> EXECUTING : dependency resolved
    VALIDATING --> REVIEWING : tests pass
    VALIDATING --> REPAIRING : tests fail (bounded)
    VALIDATING --> PARTIAL : tests fail (budget exhausted)
    REPAIRING --> EXECUTING : fix applied
    REPAIRING --> VALIDATING : retest
    REPAIRING --> FAILED : repair budget exhausted
    REVIEWING --> COMPLETED : user approved diff
    REVIEWING --> EXECUTING : user requested changes
    REVIEWING --> PARTIAL : user accepted partial results
    CANCEL_REQUESTED --> CANCELLED : cancellation complete
    COMPLETED --> [*]
    PARTIAL --> [*]
    FAILED --> [*]
    CANCELLED --> [*]
```

## Task state vs session state

Session state describes the overall coding session lifecycle. Task state (Phase 02/08) describes individual sub-tasks within the session. A session in EXECUTING may have multiple tasks in various states (SCHEDULED, RUNNING, QUEUED). Session cancellation propagates to all active tasks.

## Session persistence

| Aspect | Specification |
|--------|---------------|
| Storage | SQLite via Phase 04 memory architecture |
| Records | Session definition, plan, workspace, checkpoints, audit log |
| Retention | User-configured; completed sessions retained per policy |
| Encryption | Workspace-sensitive data encrypted at rest |

## Restart recovery

| Session state at crash | Reconciliation on restart |
|------------------------|---------------------------|
| EXECUTING | Reconciled to FAILED or READY per checkpoint |
| VALIDATING | Re-run validation or mark PARTIAL |
| REPAIRING | Resume repair loop if budget remains |
| REVIEWING | Remain in REVIEWING; resumable by user |
| READY | Remain READY; re-admitted on restart |
| PLANNING | Restart planning from last checkpoint |

## Session expiration and cleanup

- Idle sessions expire after a configured timeout (default 24h).
- Expired sessions are marked EXPIRED and archived.
- Checkpoints retained per retention policy.
- User can delete session history at any time.

## Consistency with Phase 02/08

Session states CREATED, READY, EXECUTING, COMPLETED, FAILED, CANCEL_REQUESTED, CANCELLED align with Phase 02 task lifecycle. Additional states (SCOPING, AWAITING_APPROVAL, PLANNING, VALIDATING, REPAIRING, REVIEWING, PARTIAL, BLOCKED) extend Phase 02 for coding-specific needs. Phase 08 automation states (VALIDATING, SCHEDULED, QUEUED, ADMITTED) are sub-task states within a session.

## Mermaid session sequence

```mermaid
sequenceDiagram
    participant User as User
    participant GW[Coding Request Gateway]
    participant SM[Coding Session Manager]
    participant WR[Workspace Registry]
    participant Planner[Coding Task Planner]
    participant Supervisor[Coding Agent Supervisor]

    User->>GW: request coding task
    GW->>SM: create session (CREATED)
    SM->>WR: authorize workspace
    WR-->>SM: workspace validated (SCOPING)
    SM->>Planner: generate plan
    Planner-->>SM: plan ready (PLANNING)
    SM->>User: present plan for approval
    User->>SM: approve plan
    SM-->>Supervisor: start execution (READY -> EXECUTING)
    Supervisor-->>User: progress updates
    Supervisor-->>SM: execution complete
    SM->>User: diff ready for review (REVIEWING)
```

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [WORKSPACE_MANAGEMENT.md](WORKSPACE_MANAGEMENT.md) — workspace authorization.
- [CODING_TASK_PLANNING.md](CODING_TASK_PLANNING.md) — planning workflow.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — session recovery.

## Documentation-only boundary

No session manager exists. No session persistence, restart recovery, or cleanup is implemented. All lifecycle states are proposed contracts inside Markdown only.
