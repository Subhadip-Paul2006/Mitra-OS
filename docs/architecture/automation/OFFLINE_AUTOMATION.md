# Offline Automation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design offline behavior for Mitra Automate. Basic commands, notes, scheduling, and reminders must eventually work offline per AGENTS.md invariants.

## Offline task categories

| Category | Behavior offline |
|----------|------------------|
| Local reminders | Fully supported; local notification at trigger time |
| Local file workflows | Supported if no external dependency |
| Local notifications | Supported |
| Cached task context | Supported from local cache |
| Queued external actions | Queued where authorized; executed on reconnection |
| Network-required tasks | Cannot execute; marked waiting or expired per policy |

## Offline vs online classification

| Type | Offline-executable | Online-required | Authorization refresh needed |
|------|-------------------|-----------------|------------------------------|
| Local reminder | Yes | No | No |
| Local file operation | Yes | No | No |
| Connector-triggered action | No | Yes | Rechecked on reconnection |
| Scheduled research | Cached sources only | Yes for fresh retrieval | Yes |
| Email send | Queued | Yes | Rechecked on reconnection |
| Voice command | Partial (local intent only) | Yes for remote inference | Yes |

## Network restoration

1. Network restoration is detected by the system event trigger.
2. Queued external actions are reconsidered; stale or expired ones are dropped.
3. No blind replay of consequential external actions after reconnection; each is revalidated against current authorization before execution.
4. Missed-run policy applies to time-triggered tasks missed while offline.

## Offline automation diagram

```mermaid
flowchart TB
    Network[Network state] --> Online{Online?}
    Online -- Yes --> Normal[Normal execution]
    Online -- No --> OfflineQueue[Offline queue]
    OfflineQueue --> Classify{Task type}
    Classify -- Local --> LocalRun[Run locally]
    Classify -- External --> Queued[Queue for reconnection]
    Queued --> ResumeOnConnect[Re-evaluate on network restore]
    ResumeOnConnect --> Revalidate[Revalidate authorization]
    Revalidate --> ExecOnline[Execute if still authorized]
```

## Cross-references

- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — missed-run policy.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — waiting and blocked states.
- [CONNECTOR_INTEGRATION.md](CONNECTOR_INTEGRATION.md) — connector offline sync.
- [RESEARCH_AUTOMATION.md](RESEARCH_AUTOMATION.md) — scheduled research offline behavior.