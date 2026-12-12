# Security and Threat Model

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document threats and controls for the automation subsystem. Reconciles with the existing security architecture (permission model, threat model).

## Threat-to-control matrix

| Threat | Control |
|--------|---------|
| Unauthorized workflow creation | Permission Gateway approves all triggers; external content cannot create automations |
| Prompt injection through events | Connector events sanitized before interpretation |
| Privilege escalation | No automatic elevation; helper process requires explicit authorization |
| Tool permission bypass | Child agents inherit only a strict subset of parent permissions |
| Approval replay | Single-use tokens bound to task, action, and expiry |
| Stale standing authorization | Review windows downgrade standing authorization |
| Malicious workflow definitions | Definitions validated at admission; untrusted inputs treated as data |
| Workflow dependency cycles | Cycle detection at workflow registration |
| Unbounded agent loops | Bounded depth, concurrency, and budgets |
| Notification data leakage | Sensitive content never announced aloud; privacy channel selection |
| Background persistence abuse | Background execution limited to user session; no powered-off guarantees |
| Duplicate external actions | Idempotency keys + deduplication |
| Unsafe offline replay | No blind replay after reconnection; revalidated |
| Cross-account data leakage | Connector credentials scoped per account |
| Credential misuse | No silent credential reading; OAuth/PKCE per Phase 06 |
| Resource exhaustion | Admission control and bounded queues |
| Workflow hijacking | Workflow definitions signed/verified by owner |

## Security boundary diagram

```mermaid
flowchart LR
    Untrusted[Untrusted content] --> PGW[Permission Gateway]
    PGW --> TRUSTED[Automation execution]
    TRUSTED --> External[External actions]
    PGW -.-> Audit[Audit log]
    Owner[Owner] --> PGW
    PGW --> AM[Approval Manager]
    AM --> Owner
```

## Controls

- Every automation requires a valid authorization basis.
- Read and write permissions remain separate.
- Consequential external actions require approval.
- No unrestricted autonomous tool execution.
- Emergency stop prevents new work and cancels eligible active work.
- Every automation is discoverable, inspectable, editable, and removable.

## Cross-references

- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels.
- [IDEMPOTENCY.md](IDEMPOTENCY.md) — duplicate suppression.
- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — trust boundaries.
- [WINDOWS_BACKGROUND_EXECUTION.md](WINDOWS_BACKGROUND_EXECUTION.md) — background limits.