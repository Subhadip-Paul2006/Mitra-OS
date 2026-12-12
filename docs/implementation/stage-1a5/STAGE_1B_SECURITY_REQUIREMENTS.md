# Stage 1B Security Requirements

Pre-conditions that Stage 1B implementation must satisfy before it can be considered secure enough to proceed. Derived from findings in [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) and the Stage 1A.5 audits.

## Mandatory (Blocking)

These must be addressed before Stage 1B implementation begins.

### R-01: Independent security review completed

| Field | Value |
|-------|-------|
| ID | R-01 |
| Priority | blocking |
| Requirement | An independent review agent must complete review of the Stage 1A foundation and produce findings |
| Rationale | Stage 1A.5 rules require independent review; self-review is not a substitute |
| Source | [F-01](./FINDINGS_REGISTER.md), [INDEPENDENT_SECURITY_REVIEW.md](./INDEPENDENT_SECURITY_REVIEW.md) |
| Verification | Independent review report exists; all findings addressed or accepted |

### R-02: Crash recovery for task state

| Field | Value |
|-------|-------|
| ID | R-02 |
| Priority | blocking |
| Requirement | Task state must survive process restart; in-memory `TaskTable` must be backed by persistent storage with crash recovery |
| Rationale | Without persistence, task state is lost on crash — unacceptable for an agent layer handling consequential actions |
| Source | [F-03](./FINDINGS_REGISTER.md), [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) |
| Verification | Task state persists across simulated crash/restart; no lost tasks after restart |

### R-03: Scheduler implementation for Queued/Scheduled states

| Field | Value |
|-------|-------|
| ID | R-03 |
| Priority | blocking |
| Requirement | A scheduler service must implement transitions through `Scheduled → Queued → Admitted → Running` with bounded queues and concurrency limits |
| Rationale | `max_concurrent_tasks` config bound (1–1024) must be enforced by a scheduler, not just declared |
| Source | [F-04](./FINDINGS_REGISTER.md), [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) |
| Verification | Scheduler enforces `max_concurrent_tasks`; tasks beyond limit wait in `Queued` |

### R-04: Enforced cancellation (not advisory)

| Field | Value |
|-------|-------|
| ID | R-04 |
| Priority | blocking |
| Requirement | Cancellation must be enforced, not merely advisory; long-running tasks must be interruptible with bounded response time |
| Rationale | Advisory cancellation allows rogue or stuck tasks to run indefinitely, violating the emergency cancellation invariant |
| Source | [F-05](./FINDINGS_REGISTER.md), [CANCELLATION_AUDIT.md](./CANCELLATION_AUDIT.md) |
| Verification | Cancelled tasks stop within bounded time; no task ignores cancellation indefinitely |

### R-05: Automatic permission enforcement at action boundaries

| Field | Value |
|-------|-------|
| ID | R-05 |
| Priority | blocking |
| Requirement | `PermissionGateway::decide()` must be automatically enforced at task admission, lifecycle transition, and action execution boundaries — callers cannot bypass by omission |
| Rationale | F-07: Without automatic enforcement, a single missed `decide()` call allows unauthorized action |
| Source | [F-07](./FINDINGS_REGISTER.md), [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md) |
| Verification | All consequential action paths pass through gateway; no bypass path exists |

## Recommended (Non-blocking but strongly advised)

### R-06: Persistent logging with rotation

| Field | Value |
|-------|-------|
| ID | R-06 |
| Priority | recommended |
| Requirement | Logger output persisted to disk with rotation and size bounds |
| Rationale | In-memory log buffer is lost on crash; audit trail for security decisions must persist |
| Source | [F-06](./FINDINGS_REGISTER.md) |

### R-07: Sensitive data redaction in persisted logs

| Field | Value |
|-------|-------|
| ID | R-07 |
| Priority | recommended |
| Requirement | `SENSITIVE_KEYS` redaction applied consistently to all log output, including persisted logs |
| Rationale | Prevents credential leakage in log files |
| Source | [CONFIG_LOGGING_ERROR_AUDIT.md](./CONFIG_LOGGING_ERROR_AUDIT.md) |

### R-08: Error recovery strategies encoded in types

| Field | Value |
|-------|-------|
| ID | R-08 |
| Priority | recommended |
| Requirement | `MitraError` variants should carry recovery guidance (retryable, fatal, requires-authorization) |
| Rationale | Callers need to know whether an error can be retried or requires manual intervention |
| Source | [CONFIG_LOGGING_ERROR_AUDIT.md](./CONFIG_LOGGING_ERROR_AUDIT.md) |

### R-09: ADRs marked ACCEPTED before Stage 1B

| Field | Value |
|-------|-------|
| ID | R-09 |
| Priority | recommended |
| Requirement | Architecture decisions for Stage 1B components (scheduler, persistence, vault) must be ADR-marked `ACCEPTED` before implementation |
| Rationale | Governance invariant: no implementation without accepted architecture |
| Source | [F-08](./FINDINGS_REGISTER.md) |

## Related Constraints (from AGENTS.md)

- Target Windows 10/11 x64 and 4 GB RAM without dedicated GPU
- Basic commands, notes, scheduling, reminders must work offline
- Zero cost: no paid fallback or quota evasion
- Event-driven execution, lazy initialization, bounded queues, concurrency, retries, memory
- Sensitive data local by default; non-LLM permission gate authorizes consequential actions
- Global emergency cancellation and crash recovery in interfaces
- No mandatory Docker, WSL, Python, or Node.js for end users
- No credentials in source, examples, logs, graphs, or commits

## Cross-References

- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — Source findings
- [FINAL_STAGE_1A5_REPORT.md](./FINAL_STAGE_1A5_REPORT.md) — Acceptance determination
- [AGENTS.md](../../../../AGENTS.md) — Engineering constitution and invariants