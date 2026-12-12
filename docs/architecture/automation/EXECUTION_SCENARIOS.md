# Execution Scenarios

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document end-to-end execution scenarios for Mitra Automate. Each scenario has a Mermaid sequence diagram. All scenarios unimplemented; all provider/API claims UNVERIFIED.

## Scenario 1: Create a one-time reminder

```mermaid
sequenceDiagram
    participant User as User
    participant Voice[Voice Interface]
    participant AGw[Automation Gateway]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]
    participant NM[Notification Manager]

    User->>Voice: remind me tomorrow at 9 AM
    Voice->>AGw: parsed intent (candidate)
    AGw->>User: confirm "tomorrow at 9 AM, remind you to take medication"
    User->>AGw: confirm
    AGw->>TR: persist CREATED task
    TR-->>AGw: task ID
    AGw->>DS: schedule at confirmed time
    DS-->>TR: schedule stored
    AGw-->>Voice: confirmation spoken back
```

## Scenario 2: Create a recurring reminder

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]

    User->>AGw: remind me every Monday at 9 AM
    AGw->>TR: persist recurring task definition
    TR-->>AGw: task ID + schedule
    AGw->>DS: register recurrence series
    DS-->>TR: next occurrence computed
    AGw-->>User: recurring reminder admitted
```

## Scenario 3: Schedule a calendar-driven task

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TE[Trigger Engine]
    participant Connect[Mitra Connect]
    participant Calendar[Google Calendar]

    User->>AGw: notify me 15 minutes before calendar events
    AGw->>TE: subscribe to calendar trigger
    TE->>Connect: request calendar event access
    Connect->>Calendar: authorized subscription
    Calendar-->>Connect: event change
    Connect-->>TE: trigger admitted
    TE->>AGw: schedule notification task
```

## Scenario 4: Handle a daylight saving time transition

```mermaid
sequenceDiagram
    participant System as System
    participant DS[Durable Scheduler]
    participant TQ[Task Queue]

    System->>DS: DST transition detected
    DS->>DS: recompute ambiguous local times
    alt ambiguous time
        DS->>DS: apply earlier-or-later offset policy
    end
    DS->>TQ: queue at adjusted time
```

## Scenario 5: Recover a missed reminder after sleep

```mermaid
sequenceDiagram
    participant System as System
    participant DS[Durable Scheduler]
    participant TQ[Task Queue]
    participant User as User

    System->>DS: resume after sleep
    DS->>DS: reconcile missed schedules
    alt missed-run policy = run once
        DS->>TQ: queue missed instance
    else
        alt missed-run policy = confirm
            DS->>User: request confirmation
            User-->>DS: approve
            DS->>TQ: queue missed instance
        else
            DS-->>TQ: mark EXPIRED
        end
    end
```

## Scenario 6: Recover tasks after Windows restart

```mermaid
sequenceDiagram
    participant System as System
    participant DS[Durable Scheduler]
    participant TP[Task Persistence Adapter]
    participant RAC[Resource Admission Controller]
    participant TQ[Task Queue]

    System->>DS: system restarted
    DS->>TP: load durable task state
    TP-->>DS: persisted schedules and queues
    DS->>DS: recompute schedules against current clock
    DS->>RAC: re-admit QUEUED tasks
    RAC-->>DS: admitted within budget
    DS->>TQ: queue admitted tasks
```

## Scenario 7: Pause a recurring automation

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]

    User->>AGw: pause recurring reminder
    AGw->>TR: transition task to PAUSED
    TR-->>AGw: paused
    AGw->>DS: suppress future instances while paused
    DS-->>AGw: suppression registered
    AGw-->>User: automation paused
```

## Scenario 8: Delete an automation

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TR[Task Registry]
    participant DS[Durable Scheduler]

    User->>AGw: delete automation
    AGw->>DS: cancel future instances
    DS-->>AGw: future instances cancelled
    AGw->>TR: mark task deleted, retain audit history
    TR-->>AGw: deleted
    AGw-->>User: automation deleted
```

## Scenario 9: Cancel an active workflow

```mermaid
sequenceDiagram
    participant User as User
    participant EC[Execution Coordinator]
    participant WO[Workflow Orchestrator]

    User->>EC: cancel active workflow
    EC->>WO: abort in-flight steps at safe points
    WO-->>EC: steps aborted, completed steps retained
    EC-->>User: workflow cancelled, no rollback of external effects
```

## Scenario 10: Execute a multi-step workflow

```mermaid
sequenceDiagram
    participant User as User
    participant WO[Workflow Orchestrator]
    participant TP[Task Persistence Adapter]

    User->>WO: start report generation workflow
    WO->>WO: step 1 retrieve sources
    WO-->>WO: step 1 complete
    WO->>WO: step 2 extract content
    WO-->>WO: step 2 complete
    WO->>TP: checkpoint workflow state
    WO->>WO: step 3 generate report
    WO-->>WO: step 3 complete
    WO-->>User: workflow complete
```

## Scenario 11: Request approval before sending email

```mermaid
sequenceDiagram
    participant EC[Execution Coordinator]
    participant AM[Approval Manager]
    participant User as User
    participant PGW[Permission Gateway]

    EC->>AM: submit approval request for email send
    AM->>User: present action, scope, risk level
    User->>AM: approve within expiry
    AM->>PGW: record approval token
    PGW-->>EC: proceed with approved action
    EC-->>User: email sent
```

## Scenario 12: Reject an unauthorized external action

```mermaid
sequenceDiagram
    participant EC[Execution Coordinator]
    participant PGW[Permission Gateway]
    participant User as User

    EC->>PGW: request external write
    PGW-->>EC: denied, outside approved scope
    EC-->>User: action blocked
```

## Scenario 13: Trigger a task from a calendar event

```mermaid
sequenceDiagram
    participant Calendar[Google Calendar]
    participant Connect[Mitra Connect]
    participant TE[Trigger Engine]
    participant TQ[Task Queue]

    Calendar->>Connect: event starting soon
    Connect->>TE: admit trigger event
    TE->>TE: validate user authorization
    TE->>TQ: queue notification task
```

## Scenario 14: Trigger a task from a GitHub event

```mermaid
sequenceDiagram
    participant GitHub[GitHub]
    participant Connect[Mitra Connect]
    participant TE[Trigger Engine]
    participant TQ[Task Queue]

    GitHub->>Connect: issue created in watched repo
    Connect->>TE: admit trigger event
    TE->>TE: validate user authorization and rate budget
    TE->>TQ: queue issue review task
```

## Scenario 15: Run scheduled research

```mermaid
sequenceDiagram
    participant DS[Durable Scheduler]
    participant RGw[Research Gateway]
    participant RR[Retrieval Router]
    participant ES[Evidence Store]
    participant NM[Notification Manager]

    DS->>RGw: scheduled research trigger
    RGw->>RR: retrieve authorized sources
    RR-->>RGw: retrieved content
    RGw->>ES: validate evidence against baseline
    alt meaningful change detected
        RGw->>NM: send summary notification
    else no change
        RGw-->>DS: no-op recorded
    end
```

## Scenario 16: Detect a research source change

```mermaid
sequenceDiagram
    participant RGw[Research Gateway]
    participant ES[Evidence Store]
    participant NM[Notification Manager]

    RGw->>ES: compare retrieved content to baseline
    ES-->>RGw: change detected
    RGw->>NM: notify user with evidence summary
```

## Scenario 17: Handle a disconnected connector

```mermaid
sequenceDiagram
    participant Connector[External Connector]
    participant Connect[Mitra Connect]
    participant TE[Trigger Engine]
    participant TQ[Task Queue]

    Connector->>Connect: connection lost
    Connect-->>TE: connector unhealthy
    TE->>TQ: queue dependent tasks for retry
    alt connection restored
        Connect->>TE: resume trigger admission
    else
        TE-->>User: connector unavailable, tasks queued
    end
```

## Scenario 18: Handle API quota exhaustion

```mermaid
sequenceDiagram
    participant TE[Trigger Engine]
    participant Provider[External Provider]
    participant RSup[Research Supervisor]
    participant User as User

    TE->>Provider: API request
    Provider-->>TE: quota exhausted
    TE->>RSup: mark source inaccessible
    RSup->>User: report quota exhaustion, partial results preserved
```

## Scenario 19: Queue an offline action

```mermaid
sequenceDiagram
    participant User as User
    participant AGw[Automation Gateway]
    participant TQ[Task Queue]

    User->>AGw: send email (offline)
    AGw->>TQ: queue action for reconnection
    alt network restored
        TQ->>AGw: revalidate authorization
        AGw-->>TQ: execute if still authorized
    end
```

## Scenario 20: Safely resume after network restoration

```mermaid
sequenceDiagram
    participant System as System
    participant TQ[Task Queue]
    participant AGw[Automation Gateway]
    participant PGW[Permission Gateway]

    System->>TQ: network restored
    TQ->>TQ: re-evaluate queued external actions
    alt action still authorized
        TQ->>PGW: revalidate at execution time
        PGW-->>TQ: approved
        TQ->>AGw: execute action
    else authorization changed
        TQ-->>User: action requires fresh approval
    end
```

## Scenario 21: Suppress duplicate events

```mermaid
sequenceDiagram
    participant Event[External Event]
    participant TE[Trigger Engine]
    participant TQ[Task Queue]

    Event->>TE: event A (identity X)
    TE->>TQ: queue task
    Event->>TE: event A (identity X, duplicate)
    TE->>TE: suppress duplicate within window
    TE-->>TQ: no second task queued
```

## Scenario 22: Handle an uncertain remote action result

```mermaid
sequenceDiagram
    participant EC[Execution Coordinator]
    participant Provider[External Provider]
    participant TP[Task Persistence Adapter]
    participant User as User

    EC->>TP: checkpoint intent with idempotency key
    EC->>Provider: perform action
    Provider-->>EC: timeout, outcome unknown
    EC->>TP: mark outcome unknown
    EC->>Provider: reconcile by idempotency key
    alt provider confirms acceptance
        EC->>TP: mark completed without resending
    else
        EC->>User: surface unknown outcome for decision
    end
```

## Scenario 23: Stop a runaway agent

```mermaid
sequenceDiagram
    participant User as User
    participant ESC[Emergency Stop Controller]
    participant PAS[Proactive Agent Supervisor]
    participant Agent[Proactive Agent]

    User->>ESC: emergency stop
    ESC->>PAS: halt all agents
    PAS->>Agent: stop observation cycle
    Agent-->>PAS: stopped
    ESC-->>User: all agents stopped
```

## Scenario 24: Execute emergency stop

```mermaid
sequenceDiagram
    participant User as User
    participant ESC[Emergency Stop Controller]
    participant TQ[Task Queue]
    participant DS[Durable Scheduler]

    User->>ESC: emergency stop
    ESC->>TQ: prevent new work
    ESC->>DS: cancel eligible active work
    DS-->>ESC: active work cancelled
    ESC-->>User: emergency stop complete
```

## Scenario 25: Deliver a privacy-sensitive notification

```mermaid
sequenceDiagram
    participant NM[Notification Manager]
    participant User as User

    NM->>NM: check privacy sensitivity
    alt sensitive content
        NM-->>User: deliver via private channel only, not announced aloud
    else
        NM->>User: deliver via preferred channel
    end
```

## Scenario 26: Run automation under 4 GB RAM pressure

```mermaid
sequenceDiagram
    participant RAC[Resource Admission Controller]
    participant TQ[Task Queue]
    participant EC[Execution Coordinator]

    TQ->>RAC: admit task under 4 GB pressure
    RAC-->>TQ: deny, RAM headroom insufficient
    TQ-->>EC: task deferred until memory available
```

## Scenario 27: Handle a revoked standing permission

```mermaid
sequenceDiagram
    participant User as User
    participant AM[Approval Manager]
    participant EC[Execution Coordinator]
    participant TQ[Task Queue]

    User->>AM: revoke standing permission
    AM-->>EC: permission downgraded
    EC->>TQ: pending actions requiring that permission blocked
    TQ-->>User: actions await fresh approval
```

## Scenario 28: Recover a partially completed workflow

```mermaid
sequenceDiagram
    participant WO[Workflow Orchestrator]
    participant TP[Task Persistence Adapter]
    Participant User as User

    WO->>TP: load checkpoint
    TP-->>WO: completed steps retained, in-flight steps FAILED
    WO->>WO: resume from last checkpoint
    WO-->>User: workflow resumed
```

## Documentation-only boundary

No scenario executor exists. All scenarios are conceptual descriptions inside Markdown only. No automation is performed.

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduler.
- [WORKFLOW_ORCHESTRATION.md](WORKFLOW_ORCHESTRATION.md) — workflows.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approvals.
- [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — notifications.