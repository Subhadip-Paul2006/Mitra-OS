# Mitra Core runtime

**Status: PROPOSED.** Mitra Core coordinates bootstrap, configuration, capability registration, admission, task journal, event routing, supervision, cancellation and shutdown. It does not embed model inference, voice codecs, browser research, connectors or administrative privilege. [Interactive view](../visuals/phase-02/core-runtime.html).

## Components and dependency direction

```mermaid
flowchart LR
    Client[CLI or session client] --> Admission[Admission]
    Admission --> Policy[Permission gateway]
    Admission --> Journal[(Task journal)]
    Journal --> Dispatcher[Dispatcher]
    Dispatcher --> Registry[Capability registry]
    Dispatcher --> Workers[Bounded workers]
    Supervisor[Supervisor] --> Dispatcher
    Supervisor --> Workers
```

Arrows show runtime calls. The gateway is deterministic and outside model reasoning. Core depends on abstract capability contracts; adapters depend on Core contracts, as specified in [dependency rules](../DEPENDENCY_RULES.md).

```mermaid
flowchart TB
    UI[Desktop and CLI] --> Contract[Core contracts]
    Tasks[Mitra Tasks] --> Contract
    Brain[Mitra Brain] --> Contract
    System[Mitra System] --> Contract
    Connect[Mitra Connect] --> Contract
    Core[Core implementation] --> Contract
```

Arrows here mean compile-time or protocol dependency, not authority. Optional subsystems must be replaceable without changing unrelated Core contracts.

## Startup, supervision and shutdown

```mermaid
sequenceDiagram
    participant Boot as Bootstrap
    participant Config as Configuration
    participant Store as Durable store
    participant Registry
    participant Supervisor
    Boot->>Config: Load and validate snapshot
    Boot->>Store: Open and migrate safely
    Store-->>Boot: Recovery candidates
    Boot->>Registry: Validate dependency DAG
    Boot->>Supervisor: Start essential loops
    Supervisor->>Store: Reconcile uncertain attempts
    Supervisor-->>Boot: Ready or degraded
```

Invalid security settings or incompatible schema fail closed. Optional capability failure yields degraded readiness. New effects are not admitted until recovery and policy gates are ready.

```mermaid
flowchart TB
    Root[Root supervisor] --> Admission[Admission loop]
    Root --> Event[Event router]
    Root --> Journal[Journal writer]
    Root --> Worker[Worker supervisors]
    Worker --> A[Capability A]
    Worker --> B[Capability B]
```

Every child has a cancellation owner, bounded mailbox, health signal and finite restart budget. Essential-loop failure closes admission; optional worker failure isolates its capability. No detached tasks.

```mermaid
sequenceDiagram
    participant Owner
    participant Core
    participant Worker
    participant Store
    Owner->>Core: Graceful shutdown
    Core->>Core: Close admission and set deadline
    Core->>Worker: Cancel or drain
    Worker-->>Core: Acknowledge or timeout
    Core->>Store: Persist final or interrupted state
    Core->>Core: Flush audit and close IPC
    Core-->>Owner: Exit status
```

Tokio is a **candidate**, not an installed dependency. Bounded `mpsc` suits single-consumer commands; `watch` suits latest health/config state; `oneshot` suits one response; `broadcast` may carry disposable telemetry with lag handling. A small synchronous loop is an alternative, but I/O, timers and cancellation may be harder to supervise. CPU-heavy work belongs in capped workers or processes; blocking calls must not run on event-loop threads. Thread and queue counts require measurement. See [Tokio synchronization documentation](https://docs.rs/tokio/latest/tokio/sync/).

Future acceptance requires startup ordering, corruption, child failure, bounded restart, cancellation and Windows sleep tests. All 4 GB performance goals remain **UNBENCHMARKED**. See [resources](RESOURCE_MANAGEMENT.md), [errors](ERROR_HANDLING.md) and [ADR-0016](../../decisions/ADR-0016.md).
