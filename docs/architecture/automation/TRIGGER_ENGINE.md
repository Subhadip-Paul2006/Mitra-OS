# Trigger Engine

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the trigger engine for Mitra Automate. Admits time, calendar, connector, file change, system event, user action, research result condition, network availability, resource threshold, and explicit external webhook triggers. Prevents untrusted documents, websites and messages from silently creating automations.

## Trigger types

| Type | Source | Example |
|------|--------|---------|
| Time trigger | Durable Scheduler | 9 AM reminder |
| Calendar trigger | Calendar connector | Calendar event starting |
| Connector event | Phase 06 connector | GitHub issue created |
| File change | Local file system | Document modified |
| System event | Windows system | Storage threshold crossed |
| User action | Voice or UI | Create reminder |
| Research result condition | Phase 07 research | Source change detected |
| Network availability | System | Network restored |
| Resource threshold | System | Memory above threshold |
| External webhook | Explicit user registration | Authorized webhook endpoint |

## Trigger contract

| Field | Meaning |
|-------|---------|
| Trigger ID | Unique identifier |
| Event identity | Source-specific event identifier |
| Source | Trigger origin (time, calendar, connector, etc.) |
| Conditions | Conditions that must be met for trigger to fire |
| Deduplication | Duplicate event suppression key |
| Debouncing | Minimum interval between firings |
| Cooldowns | Minimum interval between executions |
| Trigger authorization | User must authorize trigger creation |
| Event retention | How long trigger events are retained |
| Trigger expiration | When trigger stops firing |
| Replay protection | Prevent replay of old events |

## Trigger admission

1. User or system proposes a trigger.
2. Trigger Engine validates: source authorization, trigger validity, resource budget, permission scope.
3. If unauthorized: trigger rejected with reason; no silent automation creation.
4. If admitted: trigger subscription persisted; event routing configured.

## Deduplication and debouncing

- Deduplication: duplicate events with the same identity within a window are suppressed.
- Debouncing: minimum interval between trigger firings prevents burst execution.
- Cooldowns: minimum interval between task executions triggered by the same event.

## Untrusted content prevention

External content (documents, websites, messages) must not create new automations without explicit user authorization. All trigger creation from external sources requires user confirmation.

## Trigger expiration

Triggers can expire after a datetime, after N firings, or never. Expired triggers are removed from the active set.

## Mermaid trigger processing

```mermaid
flowchart TB
    Event[Event received] --> Validate[Validate trigger]
    Validate --> Auth[Authorized?]
    Auth -- No --> Reject[Reject with reason]
    Auth -- Yes --> Dedup[Duplicate within window?]
    Dedup -- Yes --> Drop[Drop duplicate]
    Dedup -- No --> Debounce[Within debounce window?]
    Debounce -- Yes --> Wait[Wait for cooldown]
    Debounce -- No --> Cooldown[Within cooldown?]
    Cooldown -- Yes --> Wait
    Cooldown -- No --> Emit[Emit to Task Queue]
    Wait --> Emit
    Drop --> End[End]
    Reject --> End
    Emit --> End
```

## Mermaid trigger admission

```mermaid
sequenceDiagram
    participant User as User
    participant TE[Trigger Engine]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]

    User->>TE: propose trigger
    TE->>TE: validate source + authorization
    alt unauthorized
        TE-->>User: reject with reason
    else authorized
        TE->>TR: persist trigger subscription
        TE->>DS: configure event routing
        TE-->>User: trigger admitted
    end
```

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduler architecture.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and transitions.
- [CONNECTOR_INTEGRATION.md](CONNECTOR_INTEGRATION.md) — connector event sources.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval for trigger creation.