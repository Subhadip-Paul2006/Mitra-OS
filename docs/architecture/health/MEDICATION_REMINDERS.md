# Medication Reminders — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design medication reminder support integrated with Phase 08 scheduling. Medication reminders confirm only the user-configured schedule; they do not confirm that a dose is medically appropriate or was taken. Mitra Health must not independently decide a medication or dosage.

## Integration with Phase 08

Medication reminders reuse Phase 08 Automation Architecture:
- Durable scheduler for reminder scheduling and recurrence.
- Human approvals for consequential actions (schedule creation/modification).
- Notification system for reminder delivery.
- Offline automation for offline reminders.
- Windows background execution for sleep/resume behavior.
- Resource management (3 profiles: Ultra Lite 4 GB / Balanced 8 GB / Performance 16 GB+).

## Medication reminder authority

| # | Principle | Description |
|---|-----------|-------------|
| 1 | User-entered schedules | All medication schedules are entered and confirmed by the user. Mitra Health does not suggest medications or dosages. |
| 2 | Schedule confirmation | Every medication schedule and modification requires explicit user confirmation. |
| 3 | No independent medical decisions | Mitra Health does not independently decide a medication, dosage, or timing. |
| 4 | Schedule confirms only configuration | A reminder confirms only the configured schedule, not that a dose is medically appropriate or was taken. |
| 5 | User-controlled updates | Users create, update, and cancel their own reminders. |
| 6 | Missed reminders | Missed reminders are logged; no automatic dose escalation or medical advice. |
| 7 | Offline reminders | Reminders work offline where feasible; delivery may be deferred when offline. |
| 8 | Time zone changes | Reminders adjust to user time zone changes; user confirms adjusted times. |
| 9 | Sleep/resume behavior | Reminders persist across Windows sleep/resume; delivery resumes after wake. |
| 10 | Notification privacy | Reminder notifications do not reveal medication details on locked screens without user consent. |

## Medication reminder workflow (Mermaid)

```mermaid
flowchart TD
    U[User enters medication schedule] --> Confirm[Explicit user confirmation]
    Confirm -->|Confirmed| Store[Store schedule in health vault]
    Confirm -->|Declined| Decline[Decline; no schedule created]
    Store --> Schedule[Durable scheduler creates reminder]
    Schedule --> Trigger[Reminder time reached]
    Trigger --> Notify[Deliver reminder notification]
    Notify -->|User acknowledges| Log[Log reminder delivery + acknowledgment]
    Notify -->|Missed| Missed[Log missed reminder]
    Missed --> Escalate[No automatic dose escalation; suggest user review]
    Update[User updates schedule] --> Confirm2[Explicit user confirmation]
    Confirm2 -->|Confirmed| Store2[Update schedule in vault]
    Cancel[User cancels reminder] --> Remove[Remove schedule from vault]
```

## Reminder lifecycle states

| State | Description |
|-------|-------------|
| CREATED | Schedule entered by user, awaiting confirmation |
| CONFIRMED | User confirmed the schedule; reminder active |
| ACTIVE | Reminder scheduled for delivery |
| DELIVERED | Reminder notification delivered; user acknowledged |
| MISSED | Reminder not acknowledged within window; logged |
| UPDATED | Schedule modified by user with new confirmation |
| CANCELLED | User cancelled the reminder; removed from vault |
| EXPIRED | Schedule reached end date; no further reminders |

## Transition rules

| Transition | Requirement |
|------------|-------------|
| CREATED → CONFIRMED | Explicit user confirmation |
| CONFIRMED → ACTIVE | Durable scheduler admission; resource check |
| ACTIVE → DELIVERED | Notification delivered; user acknowledgment |
| ACTIVE → MISSED | Notification window elapsed without acknowledgment |
| ACTIVE → UPDATED | User modification + explicit confirmation |
| ACTIVE → CANCELLED | User cancellation |
| UPDATED → ACTIVE | Updated schedule confirmed |
| Any → EXPIRED | End date reached |

## Missed reminder handling

- Missed reminders are logged with timestamp and reason.
- No automatic dose escalation, medical advice, or treatment recommendation.
- User is notified of missed reminders and offered the option to review.
- Repeated misses are logged; no clinical inference is drawn.

## Offline and sleep behavior

- Offline reminders: reminders are queued and delivered when connectivity/restored; local deterministic reminders preferred where feasible.
- Windows sleep: reminder state is checkpointed; delivery resumes after wake.
- Windows restart: reminders are recovered from checkpoint/vault; user notified of resumed schedule.

## Notification privacy

- Reminder notifications respect user privacy settings.
- Medication details are not shown on locked screens without explicit user consent.
- Notification content is minimized; users control what is displayed.

## Integration with health vault and memory

- Medication schedules stored in the Health Data Vault (encrypted, access-controlled).
- Medication schedules are user-entered (provenance = user-entered, confidence = high for schedule only).
- Schedule changes are audited with prior and new values.
- Medication schedules are NOT medical advice; they confirm only the configured schedule.

## Documentation-only boundary

Medication reminders are proposed architecture documentation. No reminder system is implemented. No real medication data is stored. No reminders are delivered. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Notification delivery mechanism and timing — UNVERIFIED.
- Offline reminder reliability on 4 GB devices — UNBENCHMARKED.
- Time zone change handling — UNVERIFIED.
- Reminder sound/visual preferences — UNVERIFIED.
