# Idempotency and Execution Guarantees

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define execution guarantees for Mitra Automate. Mitra must not promise exactly-once external effects without provider support and transactional guarantees.

## Guarantee levels

| Level | Meaning | When used |
|-------|---------|-----------|
| At-most-once | Each attempt executes at most once, may execute zero times | Irreversible actions where duplication is dangerous |
| At-least-once | Each attempt executes at least once, may execute more than once | Read-only and safely repeatable actions |
| Effectively-once | At-least-once delivery plus idempotency makes effects appear once | External actions with provider idempotency keys |

## Core rules

- Duplicate events must not cause duplicate consequential actions.
- Idempotency key is generated at task creation and persisted; retries reuse the same key.
- Unknown-outcome handling: if an external action times out and the provider state is unknown, Mitra must not blindly resend. The task enters a reconciling state and surfaces uncertainty to the user.
- Retry eligibility depends on step type: read-only steps are freely retryable; external writes require idempotency support or user confirmation.

## Idempotency key lifecycle

| Stage | Behavior |
|-------|----------|
| Creation | Key generated and stored with the task record |
| Attempt | Key passed to the external provider where supported |
| Timeout | Outcome marked unknown, never assumed failed |
| Reconcile | Provider queried for prior acceptance where an API exists |
| Duplicate detection | Same key plus same payload returns the prior result |

## Local transaction boundaries

SQLite transactions guard local state transitions atomically. A state transition and its audit record commit together. External actions are never inside a local transaction; the local record is checkpointed before the external call and reconciled after.

## Remote API uncertainty

Example: an email send request times out after the provider may already have accepted it. Mitra must not blindly resend. Mitra records the outcome as unknown, checks with the provider where possible, and asks the user when the ambiguity cannot be resolved.

## Recovery diagram

```mermaid
sequenceDiagram
    participant EC[Execution Coordinator]
    participant PGW[Permission Gateway]
    participant Provider[External Provider]
    participant TP[Task Persistence Adapter]
    participant User as User

    EC->>TP: checkpoint intent with idempotency key
    EC->>PGW: approve consequential action
    PGW-->>EC: approved
    EC->>Provider: perform action with idempotency key
    alt provider acknowledges success
        Provider-->>EC: success receipt
        EC->>TP: mark completed
    else
        alt provider times out with unknown outcome
            Provider-->>User: no response received
            EC->>TP: mark outcome unknown
            EC->>Provider: reconcile by idempotency key
            alt provider confirms prior acceptance
                EC->>TP: mark completed without resending
            else
                EC->>User: surface unknown outcome for decision
            end
        end
    end
```

## Retry eligibility table

| Step kind | Retry | Guarantee |
|-----------|-------|-----------|
| Local read | Yes | At-least-once |
| Local write | Yes, with transaction | Effectively-once |
| External read | Yes | At-least-once |
| External write with idempotency key | Yes, same key | Effectively-once |
| External write without idempotency support | Confirmation required | At-most-once |

## Cross-references

- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and retry transitions.
- [WORKFLOW_ORCHESTRATION.md](WORKFLOW_ORCHESTRATION.md) — step types and compensation.
- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — checkpointing.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — duplicate action threats.