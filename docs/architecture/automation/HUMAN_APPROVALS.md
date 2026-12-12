# Human-in-the-Loop Approvals

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define approval levels reconciled with the existing security architecture (Phase 02 permission model, ADR-0027). Never interpret silence as approval.

## Approval levels

| Level | Meaning | Authorization |
|-------|---------|---------------|
| Level 0 | Deterministic local read | Established user permissions |
| Level 1 | Low-risk reversible action | Explicit standing authorization |
| Level 2 | External write | Appropriate approval or narrowly scoped standing authorization |
| Level 3 | High-impact or irreversible action | Fresh explicit confirmation |
| Level 4 | Prohibited or unsupported action | Must not execute |

## Approval contract

| Field | Meaning |
|-------|---------|
| Approval request | Task, action, scope, requester identity, timestamp |
| Approval expiry | Requests expire after a bounded window |
| Approval scope | Exact action and arguments approved |
| Identity verification | Requester must be the task owner or an authorized delegate |
| Approval revocation | Granted approvals can be revoked before execution |
| One-time approval | Valid for a single execution |
| Standing authorization | Narrow scope, revocable, reviewed on a schedule |
| Audit records | Append-only history of requests and decisions |
| Denial behavior | Denied actions do not execute; the task records the denial |

## Rules

- Approval replay is prevented by single-use tokens bound to task, action, and expiry.
- Stale standing authorization is downgraded after its review window.
- A denied or expired approval returns the task to AWAITING_APPROVAL or FAILED; it never defaults to execution.

## Approval sequence

```mermaid
sequenceDiagram
    participant EC[Execution Coordinator]
    participant AM[Approval Manager]
    participant User as User
    participant PGW[Permission Gateway]

    EC->>AM: submit approval request
    AM->>User: present action, scope, and risk level
    alt user approves
        User->>AM: approve within expiry
        AM->>PGW: record approval token
        PGW-->>EC: proceed with approved action
    else user denies or request expires
        User->>AM: deny
        AM-->>EC: action blocked, denial recorded
    end
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — Permission Gateway and Approval Manager placement.
- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — recommendation versus authorization.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — approval replay and stale authorization threats.
- [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — approval request delivery.