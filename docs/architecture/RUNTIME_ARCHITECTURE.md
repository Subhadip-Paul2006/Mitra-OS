# Runtime architecture

## Purpose and status

This document summarizes process and resource boundaries for a future Windows runtime. The [Phase 02 runtime index](runtime/INDEX.md) owns the detailed contracts. No background agent, service or helper exists yet.

```mermaid
flowchart LR
    subgraph Session[Ordinary Windows user session]
      UI[Mitra Desktop and CLI] --> Core[Mitra Core event loop]
      Core --> Queue[Bounded work queue]
      Queue --> Workers[Lazy workers]
      Core --> Store[(Durable local state)]
      Core --> Policy{Permission gate}
    end
    Policy --> Native[Mitra System adapter]
    Policy -. explicit elevation .-> Helper[Optional privileged helper]
    Workers -. optional and consented .-> Network[Provider or connector]
```

The ordinary user session is the default. A privileged helper would be a separate process, disabled by default, with a narrow authenticated IPC contract. The event loop never waits on unbounded work. Workers start only when needed, have fixed concurrency and timeouts, and inherit a cancellation owner. Startup reconciles interrupted durable tasks before new dispatch.

## Failure and resource policy

Queue saturation returns backpressure rather than allocating indefinitely. A worker crash leaves a durable, inspectable task state; replay needs idempotency. Global emergency cancellation stops eligible tasks and subprocess trees. Optional network failure must not disable local notes or reminders. Proposed 30–60 MB core and under-100 MB Ultra Lite idle targets remain unmeasured; see [budgets](../performance/RESOURCE_BUDGETS.md).

## Open decisions and acceptance

Tokio is the proposed async candidate, still unverified against a smaller synchronous loop. Validate IPC, helper privilege and process lifetime. Acceptance needs a 4 GB CPU-only benchmark, queue saturation, crash recovery and Windows 10/11 x64 evidence. See [core runtime](runtime/CORE_RUNTIME.md), [event model](EVENT_AND_TASK_MODEL.md) and [threat model](../security/THREAT_MODEL.md).
