# Automation Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose and scope

Design the Mitra Automate subsystem: a Windows-native, Rust-first personal automation layer for one-time reminders, recurring reminders, calendar-driven scheduling, event-based triggers, time-based triggers, conditional automation, multi-step workflows, background task execution, proactive personal agents, user-defined recurring jobs, scheduled research, scheduled notifications, connector-triggered workflows, local-first execution, offline task queuing, task persistence, pause/resume/cancellation, user confirmation for sensitive actions, human-in-the-loop approvals, workflow recovery after restart, task prioritization, resource-aware scheduling, cross-application automation, user-visible activity history, emergency stop, workflow templates, and controlled agent delegation.

All components are proposed contracts, not implemented code.

## Components

Mitra Automate defines 19 components across subsystem boundaries:

| Component | Boundary | Responsibility |
|-----------|----------|----------------|
| Automation Gateway | Mitra Core ↔ Brain | Entry point for all automation requests; validates and routes to subsystems |
| Task Registry | Mitra Brain | Durable registry of task definitions, schedules, and metadata |
| Workflow Registry | Mitra Brain | Durable registry of workflow definitions and instances |
| Trigger Engine | Mitra Connect | Admits time, calendar, connector, file, system, and user triggers |
| Durable Scheduler | Mitra Core | Schedules one-time and recurring tasks; manages missed runs |
| Task Queue | Mitra Core | Bounded queue of admitted tasks awaiting execution |
| Workflow Orchestrator | Mitra Brain | Executes multi-step workflows with checkpoints and compensation |
| Proactive Agent Supervisor | Mitra Brain | Supervises bounded proactive agents; enforces budgets |
| Event Router | Mitra Core | Routes events from triggers to tasks and workflows |
| Permission Gateway | Mitra Core | Non-LLM permission gate for consequential actions |
| Approval Manager | Mitra Brain | Manages approval requests, standing authorization, and audit |
| Notification Manager | Mitra Core | Routes notifications through desktop, tray, voice, and authorized channels |
| Resource Admission Controller | Mitra Core | Admits tasks based on CPU, RAM, disk, network, and concurrency budgets |
| Execution Coordinator | Mitra Core | Coordinates task execution, cancellation, and completion |
| Retry Manager | Mitra Core | Manages retry logic with bounded attempts and backoff |
| Task Persistence Adapter | Mitra Memory | Persists task state, schedules, and checkpoints to SQLite |
| Recovery Manager | Mitra Core | Recovers tasks after restart, sleep, or failure |
| Audit and Observability Manager | Mitra Core | Records audit events and exposes metrics |
| Emergency Stop Controller | Mitra Core | Prevents new work and cancels eligible active work |

## Subsystem boundaries

Mitra Automate reuses existing runtime, connector, memory and security contracts from Phases 02–07:

- **Mitra Core**: event bus, lifecycle, cancellation, resource admission, subsystem registration
- **Mitra Brain**: task registry, workflow registry, workflow orchestration, proactive agent supervision
- **Mitra Memory**: task persistence, checkpoints, source catalog, semantic memory (Phase 04)
- **Mitra Connect**: trigger admission from connector events, credential management (Phase 06)
- **Mitra Research**: scheduled research, source refresh, change detection (Phase 07)
- **Mitra Voice**: voice-driven automation creation, approval, emergency stop (Phase 05)
- **Mitra System**: Windows background execution, power management
- **Mitra Health**: information-only; reports automation health without executing
- **Mitra Code**: authorized coding jobs as workflow steps

No second independent task execution infrastructure is designed. All automation builds on the Phase 02 task lifecycle and cancellation contract.

## Mermaid system diagram

```mermaid
flowchart TB
    Owner[Owner] --> Gateway[Automation Gateway]
    Gateway --> Registry[Task Registry]
    Gateway --> WFReg[Workflow Registry]
    Gateway --> Trigger[Trigger Engine]
    Gateway --> Scheduler[Durable Scheduler]
    Scheduler --> Queue[Task Queue]
    Queue --> Coordinator[Execution Coordinator]
    Coordinator --> Orchestrator[Workflow Orchestrator]
    Coordinator --> Permission[Permission Gateway]
    Permission --> Approval[Approval Manager]
    Orchestrator --> Notify[Notification Manager]
    Trigger --> EventRouter[Event Router]
    EventRouter --> Queue
    Supervisor[Proactive Agent Supervisor] --> EventRouter
    Persist[Task Persistence Adapter] <--> Coordinator
    Recover[Recovery Manager] --> Coordinator
    Resource[Resource Admission Controller] --> Queue
    Retry[Retry Manager] --> Coordinator
    Audit[Audit and Observability Manager] --> Coordinator
    Emergency[Emergency Stop Controller] --> Queue
    Emergency --> Coordinator
    Connect[Mitra Connect] --> Trigger
    Research[Mitra Research] --> Trigger
    Voice[Mitra Voice] --> Gateway
    style Owner fill:#f9f,stroke:#333
    style Permission fill:#f96,stroke:#333
    style Emergency fill:#f66,stroke:#333
```

## Data flow

1. Owner submits an automation request via voice, UI, or connector event.
2. Automation Gateway validates intent, authorization, and resource budget.
3. Task Registry persists the task definition; Workflow Registry persists workflow definitions.
4. Trigger Engine admits triggers; Durable Scheduler schedules execution.
5. Task Queue holds admitted tasks; Resource Admission Controller enforces budgets.
6. Execution Coordinator runs tasks via Workflow Orchestrator; Permission Gateway approves consequential actions.
7. Approval Manager handles human-in-the-loop approvals; Notification Manager delivers results.
8. Task Persistence Adapter checkpoints state; Recovery Manager handles restart recovery.
9. Audit and Observability Manager records all events; Emergency Stop Controller can halt all work.

## Trust boundaries

- Permission Gateway is the final authority for consequential actions; no model may bypass it.
- Approval Manager enforces approval levels (0–4) for external writes and high-impact actions.
- Emergency Stop Controller can prevent new work and cancel eligible active work.
- All browser content, connector results, and external events are untrusted data.

## Resource implications

- Bounded task concurrency per resource profile (Ultra Lite / Balanced / Performance).
- Small resident workers on Ultra Lite; lazy agent activation.
- Idle suspension and power-aware scheduling.
- All budgets UNBENCHMARKED against target hardware (Windows 10/11 x64, 4 GB RAM, no GPU).

## Failure modes

- Trigger admission failure: trigger rejected with reason; no silent automation creation.
- Scheduler failure: missed-run policy applies (skip, run once on resume, or user confirmation).
- Workflow failure: compensation where possible; partial completion recorded; retry bounded.
- Browser crash: extraction failure noted; partial results preserved.
- Connector disconnection: offline queue; safe resumption on reconnection.
- Power loss: durable SQLite persistence; restart reconciliation.

## Dependencies

- Phase 02: task lifecycle, cancellation, event model
- Phase 03: model gateway, quota management
- Phase 04: SQLite memory storage, source catalog
- Phase 05: voice interaction
- Phase 06: connector lifecycle, registry, credentials
- Phase 07: research automation, source provenance, evidence model

## Acceptance criteria

- Coherent subsystem registry with no dependency cycles.
- Mermaid diagrams validated with 0 syntax failures.
- Threat model documented with controls mapped to threats.
- All components marked UNIMPLEMENTED.
- Documentation-only boundary verified.

## Open decisions

- Exact Windows background execution mechanism (in-process vs service vs Task Scheduler).
- Recurrence expression format (cron-like vs custom).
- Approval UI design.
- Notification channel prioritization.

## Cross-references

- [AUTOMATION_TAXONOMY.md](AUTOMATION_TAXONOMY.md) — automation classes and risk levels.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and transitions.
- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduler architecture.
- [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger admission.
- [WORKFLOW_ORCHESTRATION.md](WORKFLOW_ORCHESTRATION.md) — multi-step workflows.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels.
- [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — notification routing.
- [WINDOWS_BACKGROUND_EXECUTION.md](WINDOWS_BACKGROUND_EXECUTION.md) — Windows lifecycle.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — threat model.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.