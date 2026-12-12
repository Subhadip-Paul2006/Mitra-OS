# Task Lifecycle Ownership Reconciliation — Loop B

**Status: Stage 0 finding — proposed reconciliation, documentation only.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or runtime behavior is changed by this document. All components and transitions described are UNIMPLEMENTED contracts.

## Purpose

Reconcile the competing task lifecycle designs across Phase 02 (Mitra Core), Phase 08 (Mitra Automate), and Phase 09 (Mitra Code coding sessions) so that Stage 1 has one unambiguous, Core-owned canonical task lifecycle with every cross-phase state mapped to an owner. This resolves contradiction CP-01 (Phase 02 Core 12-state lifecycle vs Phase 08 Automate 16-state lifecycle) identified in the Phase 13 audit.

## Source specifications reviewed

| Document | Phase | Subsystem | States | Owner concept |
|---|---|---|---|---|
| docs/architecture/runtime/TASK_LIFECYCLE.md | 02 | Mitra Core | Created, Validating, AwaitingAuthorization, Queued, Running, Waiting, RetryScheduled, RecoveryRequired, Cancelling, Succeeded, Failed, TimedOut, Cancelled (13 incl. terminal) | "Lifecycle owner" performs CAS on (task_id, state_version, attempt_generation); permission gateway authoritative |
| docs/architecture/automation/TASK_LIFECYCLE.md | 08 | Mitra Automate | CREATED, VALIDATING, AWAITING_APPROVAL, SCHEDULED, QUEUED, ADMITTED, RUNNING, PAUSING, PAUSED, RETRY_WAIT, COMPLETED, FAILED, CANCEL_REQUESTED, CANCELLED, EXPIRED, BLOCKED (16) | "Task owner" = user who created the task, immutable after creation; Automation Gateway creates records |
| docs/architecture/coding/CODING_SESSION_LIFECYCLE.md | 09 | Mitra Code | CREATED, SCOPING, PLANNING, AWAITING_APPROVAL, READY, EXECUTING, VALIDATING, REPAIRING, REVIEWING, COMPLETED, PARTIAL, FAILED, CANCEL_REQUESTED, CANCELLED, BLOCKED (14) | Session owner; session cancellation propagates to active tasks |
| ADR-0018 / ADR-0019 / ADR-0020 | 02 | Core | Admission, lifecycle+attempts, hierarchical cancellation | Core runtime contract owns detailed semantics |
| ADR-0096 | 08 | Automate | Unified 16-state lifecycle | Automation-specific extension of Phase 02 |
| ADR-0107 | 12 | Core | Emergency Stop Controller | Global emergency cancellation, Core boundary |

Supporting: docs/architecture/automation/DURABLE_SCHEDULER.md, WINDOWS_BACKGROUND_EXECUTION.md (Loop C); docs/security/PERMISSION_MODEL.md (Loop D).

## Contradiction CP-01: what conflicts

1. **State vocabulary diverges.** Phase 02 Core has `Waiting`, `RetryScheduled`, `RecoveryRequired`, `Cancelling`, `TimedOut`. Phase 08 Automate has `SCHEDULED`, `ADMITTED`, `PAUSING`, `PAUSED`, `EXPIRED`, `BLOCKED`. Neither set is a superset of the other, so a worker written to one contract cannot interpret the other's states.

2. **"Owner" means two different things.** Phase 02's "lifecycle owner" is the component holding compare-and-swap authority over `(task_id, state_version, attempt_generation)` — an implementation role, never named. Phase 08's "task owner" is the user who created the task, immutable after creation. Two roles share one word with no disambiguation anywhere in the docs.

3. **Recovery semantics diverge.** Phase 02 treats an effect with unknown outcome as `RecoveryRequired` (blocked until proven safe, never re-executed). Phase 08 reconciles RUNNING tasks at crash to `FAILED` or `RETRY_WAIT` — no uncertain-effect state, so an interrupted effect can be falsely retried or falsely marked failed.

4. **Cancellation diverges.** Phase 02 has `Cancelling` → `Cancelled` or `RecoRequired` with worker stop-signal reconciliation and a stop deadline. Phase 08 has `CANCEL_REQUESTED` → `CANCELLED` with no recovery branch and no stop deadline.

5. **Terminal handling diverges.** Phase 02: terminal states never reopen; duplicate completions ignored and audited. Phase 08: terminal states are archived; no duplicate-completion rule stated.

6. **Scheduler boundary is implicit.** Phase 08 inserts `SCHEDULED` (Durable Scheduler assigns execution time) and `ADMITTED` (Resource Admission Controller) between validation and running, but Phase 02's contract has no equivalent admission-gated queue states.

## Reconciliation decision

**Canonical lifecycle: Phase 02 Core owns the state machine.** Mitra Core is the lifecycle owner: it holds CAS authority, journals every entry/exit, and rejects stale or invalid transitions. This matches ADR-0018/0019/0020 ("the linked Phase 02 runtime contract owns the detailed semantics") and AUTOMATION_ARCHITECTURE.md ("No second independent task execution infrastructure is designed. All automation builds on the Phase 02 task lifecycle and cancellation contract").

**Phase 08 and Phase 09 states are extensions layered on the Core machine**, not a competing machine. Each extension state maps to a Core state or a named substate, so every automation or coding-session task is always in exactly one Core state at any time.

### Canonical state set (Core-owned)

| Canonical state | Meaning | Entry rule | Allowed exits |
|---|---|---|---|
| Created | Task envelope persisted before admission | Task created with valid envelope | Validating, Cancelling |
| Validating | Validator owns task; admission deadline applies | Validator accepts task | AwaitingAuthorization, Queued, Failed, Cancelling |
| AwaitingAuthorization | Scoped approval requested | Approval required at validation | Queued, Failed, Cancelling |
| Scheduled | Admitted with assigned execution time (Automation extension) | Scheduler assigns time | Queued, Expired, Cancelling |
| Queued | Authorized and durable, waiting for capacity | Admission passed | Running, Failed, Cancelling |
| Admitted | Resource admission passed; ready for execution (Automation extension) | Resource Admission Controller admits | Running, Cancelling |
| Running | Fresh attempt lease and resources | Executor acquires attempt | Waiting, RetryScheduled, RecoveryRequired, Succeeded, Failed, TimedOut, Cancelling |
| Waiting | Tagged dependency/network wait | Dependency or network block | Queued, Failed, TimedOut, Cancelling |
| RetryScheduled | Safe failure, finite backoff, due time persisted | Safe retry within budget | Queued, Failed, TimedOut, Cancelling |
| RecoveryRequired | Interrupted attempt, effect uncertain | Effect may have committed | Queued, Succeeded, Failed, Cancelling |
| Cancelling | Stop intent persisted; stop deadline applies | Cancel accepted from any nonterminal state | Cancelled, RecoveryRequired |
| Cancelled | Stopped and reconciled | Cancellation complete | (terminal) |
| Succeeded | Committed result | Execution committed | (terminal) |
| Failed | Final error or exhausted retries | Failure recorded | (terminal) |
| TimedOut | Global or state deadline exceeded | Deadline reached | (terminal) |
| Expired | Schedule passed without execution (Automation extension) | Scheduler missed-run policy | (terminal, archived) |

### Automation extension mapping (Phase 08 → Core)

| Phase 08 state | Reconciled to | Notes |
|---|---|---|
| CREATED | Created | Same |
| VALIDATING | Validating | Same |
| AWAITING_APPROVAL | AwaitingAuthorization | Same |
| SCHEDULED | Scheduled | Core records assigned time; Durable Scheduler (Core boundary) drives the transition |
| QUEUED | Queued | Same |
| ADMITTED | Admitted | Core records resource admission; Resource Admission Controller drives |
| RUNNING | Running | Same |
| PAUSING / PAUSED | Running substate (paused flag) | Pause is a Running substate with safe-point tag, not a top-level state |
| RETRY_WAIT | RetryScheduled | Same |
| COMPLETED | Succeeded | Same |
| FAILED | Failed | Same |
| CANCEL_REQUESTED | Cancelling | Same |
| CANCELLED | Cancelled | Same |
| EXPIRED | Expired | Terminal; scheduler applies missed-run policy before transition |
| BLOCKED | Waiting with external-dependency tag | Same semantics as Waiting |

### Coding-session mapping (Phase 09 → Core + session machine)

| Phase 09 session state | Reconciled to | Notes |
|---|---|---|
| CREATED / SCOPING / PLANNING | Session-local states (session machine, not task states) | Sessions own their own machine; sub-tasks inside a session use Core states |
| READY | Session-local | Plan approved; sub-tasks enter Scheduled/Queued |
| EXECUTING | Session-local; sub-tasks in Running | Session cancellation propagates to all active sub-tasks |
| VALIDATING / REPAIRING / REVIEWING | Session-local | Sub-tasks remain in their Core states |
| COMPLETED / PARTIAL / FAILED / CANCELLED | Session-local terminal states | Sub-tasks reconcile per Core terminal rules |

A coding session is not a task: it owns a session state machine; its sub-tasks are tasks in Core states. Session `EXECUTING` may contain tasks in `Scheduled`, `Queued`, `Running`, `Waiting`, etc.

## Ownership matrix

| Concern | Owner | Rationale |
|---|---|---|
| Canonical lifecycle state machine + CAS | Mitra Core (lifecycle owner) | ADR-0018/0019/0020; no second execution infrastructure |
| Task creation record | Automation Gateway (Brain) | Creates CREATED task with trigger, idempotency key, permission scope |
| Schedule computation and missed-run policy | Durable Scheduler (Core boundary) | Drives Created→Scheduled→Queued; hands admitted tasks to Task Queue |
| Resource admission | Resource Admission Controller (Core) | Drives Queued→Admitted |
| Execution, cancellation, completion | Execution Coordinator (Core) | Holds attempt leases; runs Cancellation contract |
| Permission approval for consequential actions | Permission Gateway (Core) | Independent, fail-closed, authoritative (Loop D assigns detailed ownership) |
| Task owner (user) | The user who created the task | Immutable after creation; agent-delegated tasks inherit parent owner |
| Session machine | Coding session manager (Code) | Separate from task machine; propagates cancellation to sub-tasks |
| Emergency stop | Emergency Stop Controller (Core) | Global stop; ADR-0107 |

### Disambiguation of "owner"

- **Lifecycle owner** = the Core component holding CAS authority on `(task_id, state_version, attempt_generation)`. Never the end user.
- **Task owner** = the user who created the task; immutable; used for approvals and audit.

Every future doc must use one of these two terms and never the bare word "owner".

## Unresolved after reconciliation (open decisions, Stage 1)

- Exact CAS versioning format and journal schema (persistence layer is Phase 04; unimplemented).
- Lease duration for Running attempts and stop deadline values — unbenchmarked; measure on target hardware (4 GB RAM, Windows 10/11 x64, no GPU).
- Whether `Expired` and `Admitted` are persisted as distinct Core states or as tagged sub-states of Queued/Running.
- Pause safe-point contract for running workers.
- Interaction of Emergency Stop with `RecoveryRequired` states (user restart required per ADR-0107).

## Verification status

UNVERIFIED — documentation only. No code exists to test transitions, races, expiry, or crash boundaries. Future acceptance (per ADR-0019): exhaustive transition-table tests, duplicate completion, cancellation race, timeout during effect, authorization expiry, and parent-child crash tests.

## Cross-references

- docs/architecture/runtime/TASK_LIFECYCLE.md — Phase 02 authoritative contract
- docs/architecture/automation/TASK_LIFECYCLE.md — Phase 08 16-state lifecycle
- docs/architecture/coding/CODING_SESSION_LIFECYCLE.md — Phase 09 session lifecycle
- docs/architecture/automation/DURABLE_SCHEDULER.md — scheduler drives Scheduled→Queued
- docs/architecture/automation/WINDOWS_BACKGROUND_EXECUTION.md — wake/resume reconciliation (Loop C)
- docs/security/PERMISSION_MODEL.md — permission gateway (Loop D)
- ADR-0018 / ADR-0019 / ADR-0020 / ADR-0096 / ADR-0107
