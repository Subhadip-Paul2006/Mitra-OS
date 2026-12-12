# Appointment Workflows — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design appointment reminder and follow-up workflow support integrated with Phase 08 scheduling and Phase 06 connectors. Mitra Health does not silently book appointments or transmit medical information.

## Integration with existing infrastructure

- **Phase 08 Automation**: durable scheduler for appointment reminders; human approvals for consequential actions; notification system; offline automation; Windows background execution.
- **Phase 06 Connectors**: calendar integration (read-only where supported); no silent booking or transmission via connectors.
- **Phase 04 Memory**: appointment notes stored in health vault with provenance.

## Appointment workflow features

| # | Feature | Description | Authority |
|---|---------|-------------|-----------|
| 1 | Appointment reminders | Remind user of upcoming appointments | User-entered appointment |
| 2 | Follow-up scheduling | Support user in scheduling follow-up appointments | User initiates |
| 3 | User-controlled notes | User adds notes to appointments | User-owned |
| 4 | Questions for clinicians | User prepares questions to ask clinicians | User-owned |
| 5 | Preparation checklists | User creates checklists for appointment preparation | User-owned |
| 6 | Reminder confirmation | User confirms reminder settings | Explicit user confirmation |
| 7 | Calendar integration | Read calendar for appointment reminders (where supported and consented) | Calendar read consent |

## Key rules

1. **No silent booking.** Mitra Health never books appointments automatically. All appointments are user-initiated.
2. **No silent transmission.** Medical information is never transmitted via connectors without explicit user consent.
3. **User-controlled notes.** Appointment notes, questions, and checklists are created and controlled by the user.
4. **Calendar read-only where supported.** Calendar integration reads appointment data only with explicit consent; no writes without confirmation.
5. **Reminder confirmation.** Appointment reminders require explicit user confirmation before activation.

## Appointment workflow (Mermaid)

```mermaid
flowchart TD
    U[User creates appointment] --> Confirm[Explicit user confirmation]
    Confirm -->|Confirmed| Store[Store appointment in health vault/calendar]
    Confirm -->|Declined| Decline[Decline; no appointment stored]
    Store --> Schedule[Durable scheduler creates reminder]
    Schedule --> Remind[Reminder before appointment]
    Remind --> Notify[Deliver reminder notification]
    Notify -->|User acknowledges| Log[Log reminder delivery]
    Notes[User adds notes/questions/checklist] --> StoreNotes[Store notes in health vault]
    StoreNotes --> Provenance[Provenance = user-entered]
    FollowUp[User schedules follow-up] --> Confirm2[Explicit user confirmation]
    Confirm2 -->|Confirmed| Store2[Store follow-up appointment]
    Transmit[External transmission] --> Consent[Explicit user consent required]
    Consent -->|Declined| NoTransmit[No transmission]
```

## Appointment states

| State | Description |
|-------|-------------|
| CREATED | Appointment entered by user, awaiting confirmation |
| CONFIRMED | User confirmed; reminder scheduled |
| ACTIVE | Appointment upcoming; reminders active |
| COMPLETED | Appointment passed; notes retained |
| CANCELLED | User cancelled; removed from active reminders |
| RESCHEDULED | Appointment moved; new reminder created with confirmation |

## Calendar integration rules

| Aspect | Rule |
|--------|------|
| Read access | Only with explicit user calendar consent |
| Write access | No automatic writes; user confirms any calendar modification |
| Transmission | No medical information transmitted without explicit consent |
| Connector use | Phase 06 connectors used only with user authorization |
| Offline | Appointments stored locally; calendar sync when network restored |

## Preparation support

- Users may create preparation checklists for appointments (user-owned).
- Users may prepare questions for clinicians (user-owned).
- Users may add appointment notes (user-owned).
- None of these are transmitted without explicit user consent.

## Documentation-only boundary

Appointment workflows are proposed architecture documentation. No appointment system is implemented. No real appointments are stored. No calendar access is performed. No reminders are delivered. Implementation requires explicit owner authorization.

## Open decisions

- Calendar connector selection and consent flow — UNVERIFIED.
- Reminder timing and recurrence — UNVERIFIED.
- Offline appointment storage and sync — UNVERIFIED.
