# Durable Scheduler

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the durable scheduler architecture for Mitra Automate. Supports one-time tasks, recurring tasks, calendar-based triggers, fixed intervals, calendar-aware recurrence, time zones, daylight saving time, missed executions, schedule edits, schedule deletion, task deduplication, idempotent scheduling, restart recovery, clock changes, sleep and resume.

## Scheduler architecture

The Durable Scheduler owns schedule computation, trigger time determination, missed-run handling, and schedule persistence. It does not execute tasks; it hands admitted tasks to the Task Queue.

```mermaid
flowchart TB
    Def[Task Definition] --> Validate[Validate schedule]
    Validate --> OneTime[One-time task]
    Validate --> Recurring[Recurring task]
    OneTime --> Compute[Compute single run time]
    Recurring --> Recur[Compute recurrence series]
    Compute --> Store[Persist schedule in SQLite]
    Recur --> Store
    Store --> Wait[Wait for trigger time]
    Wait --> Due[Due now?]
    Due -- No --> Wait
    Due -- Yes --> Emit[Emit to Task Queue]
    Emit --> Check[Recurring?]
    Check -- Yes --> Next[Compute next occurrence]
    Next --> Store
    Check -- No --> Complete[Mark COMPLETED]
    Missed[Missed run detected] --> Policy[Missed-run policy]
    Policy --> Skip[Skip instance]
    Policy --> RunOnce[Run once on resume]
    Policy --> Confirm[Require user confirmation]
```

## Supported schedule types

| Type | Description |
|------|-------------|
| One-time | Single execution at specified datetime |
| Fixed interval | Every N minutes/hours/days |
| Daily | Every day at specified local time |
| Weekly | Specified weekdays at specified local time |
| Monthly | Specified day of month at specified local time |
| Specific dates | List of calendar dates |
| Business days | Weekdays only, excluding holidays |
| Calendar-based | Calendar event-driven recurrence |
| Cron-like | Cron-like expressions where justified |

## Time semantics

- Local time: user's configured time zone.
- UTC: internal storage and comparison.
- Time zone identifier: IANA time zone ID (e.g., "America/New_York").
- Daylight saving transitions: handled per time zone rules.
- Ambiguous times: explicit scheduling policy required (earlier or later offset).
- Nonexistent local times: explicit scheduling policy required (skip or shift).
- Leap days: February 29 handled in monthly/yearly recurrence.
- Month-end behavior: schedule validity defined for months without the specified day.
- Schedule validity: start and optional end datetime.
- Recurrence exceptions: specific dates excluded from recurrence.

## Missed-run policies

| Policy | Behavior |
|--------|----------|
| Skip | Missed instance is marked EXPIRED; next instance computed independently |
| Run once on resume | Missed instance runs once when system resumes |
| Require user confirmation | User is asked whether to run missed instance |

Avoid unbounded catch-up execution. At most one catch-up run per missed instance.

## Schedule edits and deletion

- Schedule edits: new schedule applies to future instances only; in-flight instances unaffected.
- Schedule deletion: future instances cancelled; completed instances retained in audit log.
- Task deduplication: idempotency key prevents duplicate schedules for the same task definition.
- Idempotent scheduling: scheduling the same task twice with the same key is a no-op.

## Restart recovery

- Durable SQLite persistence: schedule state survives restart.
- Clock changes: schedules recomputed against new clock; missed runs handled per policy.
- Sleep and resume: missed runs during sleep handled per missed-run policy.
- System restart: scheduler reconciles state on startup; pending schedules resumed.

## Windows background execution evaluation

| Approach | Privilege | Installation | User-session constraints | Verdict |
|----------|-----------|--------------|-------------------------|---------|
| In-process scheduler | User session | None | Runs only while Mitra process active | Feasible for Ultra Lite |
| Windows Task Scheduler | User or system | Task registration | May not run after logout; depends on configuration | Feasible with limits |
| Windows service | System | Service installation | Runs in session 0; no UI access | Not preferred for user automation |
| User-session background process | User session | Startup registration | Runs while user logged in | Feasible for Balanced/Performance |
| Hybrid architecture | Mixed | Task + startup | Best coverage across power states | Recommended |

Do not assume a normal desktop application can always run after logout. Do not assume Windows Task Scheduler guarantees execution while the machine is powered off. A sleeping or powered-off computer cannot execute local tasks.

## Wake, resume and missed-run policies

- Wake: scheduler wakes on system resume; reconciles missed runs.
- Resume: PAUSED tasks remain PAUSED; QUEUED tasks re-admitted.
- Missed-run: policy applied per instance; bounded catch-up.
- Power loss: durable state recovered on restart; no execution while powered off.

## Mermaid missed-run recovery

```mermaid
sequenceDiagram
    participant System as System
    participant DS[Durable Scheduler]
    participant TQ[Task Queue]
    participant User as User

    System->>DS: resume after sleep
    DS->>DS: reconcile missed schedules
    alt missed-run policy = skip
        DS-->>TQ: mark EXPIRED
    else
        alt missed-run policy = run once
            DS->>TQ: queue missed instance
        else
            alt missed-run policy = confirm
                DS->>User: request confirmation
                User-->>DS: approve / deny
                DS->>TQ: queue if approved
            end
        end
    end
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and transitions.
- [TIME_AND_RECURRENCE.md](TIME_AND_RECURRENCE.md) — recurrence models and time semantics.
- [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger admission.
- [WINDOWS_BACKGROUND_EXECUTION.md](WINDOWS_BACKGROUND_EXECUTION.md) — Windows lifecycle.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — Windows Task Scheduler research.