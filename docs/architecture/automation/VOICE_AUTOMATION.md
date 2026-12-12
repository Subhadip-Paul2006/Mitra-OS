# Voice Automation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate with Phase 05 voice architecture. Voice workflows for creating reminders, scheduling recurring tasks, reviewing upcoming tasks, cancelling reminders, pausing agents, approving actions, asking progress, and emergency stop.

## Voice workflows

| Workflow | Confirmation needed |
|----------|---------------------|
| Create reminder | Confirm time and message |
| Schedule recurring task | Confirm recurrence pattern |
| Review upcoming tasks | None (read-only) |
| Cancel reminder | Confirm target reminder |
| Pause agent | Confirm target agent |
| Approve action | Confirm action scope |
| Ask progress | None (read-only) |
| Emergency stop | Confirmed on detection |

## Voice constraints

- Speech recognition ambiguity: understood intent must be rephrased back for confirmation before consequential automation.
- Time interpretation: ambiguous times resolved against explicit scheduling policy.
- User identity: voice alone does not establish identity for Level 2+ actions.
- Sensitive voice actions require additional confirmation.
- Offline capability: local intent recognition offline; remote inference requires network.
- Spoken notification privacy: sensitive content not announced aloud without privacy policy.

A misunderstood voice command must not create a consequential automation without confirmation.

## Voice-to-scheduler sequence

```mermaid
sequenceDiagram
    participant User as User
    participant Voice[Voice Interface]
    participant AGw[Automation Gateway]
    participant DS[Durable Scheduler]
    participant TR[Task Registry]

    User->>Voice: "remind me tomorrow at 9"
    Voice->>AGw: parsed intent (candidate)
    AGw->>User: confirm "tomorrow at 9 AM, remind you to X"
    User->>AGw: confirm
    AGw->>TR: persist CREATED task
    AGw->>DS: schedule at confirmed time
    DS-->>TR: schedule stored
    AGw-->>Voice: confirmation spoken back
```

## Cross-references

- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task creation.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — schedule computation.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — confirmation semantics.
- [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — spoken notification privacy.