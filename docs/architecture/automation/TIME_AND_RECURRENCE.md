# Time and Recurrence

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design recurrence models and time semantics for Mitra Automate. Defines how schedules are expressed, interpreted, and recovered across time zone changes, daylight saving transitions, and clock adjustments.

## Recurrence models

| Model | Description |
|-------|-------------|
| Every N minutes | Fixed interval recurrence |
| Daily | Every day at specified local time |
| Weekly | Specified weekdays at specified local time |
| Monthly | Specified day of month at specified local time |
| Specific weekdays | Monday–Friday or custom weekday set |
| Specific calendar dates | List of exact dates |
| Business days | Weekdays only |
| Cron-like expressions | Cron-like syntax where justified |
| Calendar-based recurrence | Tied to calendar events |

## Time model

| Field | Meaning |
|-------|---------|
| Local time | User-configured time zone wall-clock time |
| UTC | Internal storage and comparison |
| Time zone identifier | IANA time zone ID |
| Daylight saving transitions | Handled per IANA rules |
| Start datetime | Inclusive schedule start |
| End datetime | Optional inclusive schedule end |
| Recurrence exceptions | Dates excluded from recurrence |

## Daylight saving time

Ambiguous local times (occurring twice during fall-back) require an explicit scheduling policy: use the earlier offset or the later offset. Nonexistent local times (skipped during spring-forward) require an explicit policy: skip the occurrence or shift to the nearest valid time.

## Leap days and month-end

- February 29: monthly recurrence on the 29th does not fire in non-leap years unless explicitly configured.
- Month-end: recurrence on day 31 does not fire in months with fewer than 31 days; policy defines whether to use month-end or skip.

## Schedule validity

Each schedule has a start datetime and optional end datetime. Recurrence exceptions can exclude specific dates. A schedule is valid between start and end, inclusive, subject to exceptions.

## Missed-run policies

| Policy | Behavior |
|--------|----------|
| Skip | Missed instance marked EXPIRED; next instance independent |
| Run once on resume | Missed instance runs once when system resumes |
| Require user confirmation | User asked whether to run missed instance |

Avoid unbounded catch-up execution. At most one catch-up run per missed instance.

## Mermaid recurrence workflow

```mermaid
flowchart TD
    Start[Schedule trigger fires] --> Check[Within validity window?]
    Check -- No --> Expire[Mark EXPIRED]
    Check -- Yes --> DST[DST transition?]
    DST -- Ambiguous --> PolicyA[Apply DST ambiguity policy]
    DST -- Nonexistent --> PolicyB[Apply nonexistent time policy]
    DST -- Normal --> Compute[Compute next occurrence]
    PolicyA --> Compute
    PolicyB --> Compute
    Compute --> Emit[Emit to Task Queue]
    Emit --> Recurring{Recurring?}
    Recurring -- Yes --> Next[Compute next occurrence]
    Next --> Store[Persist next schedule]
    Recurring -- No --> Complete[Mark COMPLETED]
    Store --> End[End]
    Complete --> End
```

## Mermaid recovery after clock change

```mermaid
sequenceDiagram
    participant System as System
    participant DS[Durable Scheduler]
    participant TQ[Task Queue]

    System->>DS: clock changed / resume
    DS->>DS: recompute schedules against new clock
    alt schedule in future
        DS->>TQ: queue at new time
    else
        alt schedule missed
            DS->>DS: apply missed-run policy
        end
    end
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduler architecture.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and transitions.
- [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger admission.