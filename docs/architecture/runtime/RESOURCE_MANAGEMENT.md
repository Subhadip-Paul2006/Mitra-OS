# Resource management

**Status: PROPOSED; all numeric targets UNBENCHMARKED.** Purpose: keep the future runtime responsive on a 4 GB Windows device without treating total RAM as Mitra's budget. Windows and other apps retain priority. [Interactive view](../visuals/phase-02/resource-management.html).

| Profile | System RAM | Proposed Mitra private commit cap | Active tasks | Browser workers | AI requests | Voice |
|---|---:|---:|---:|---:|---:|---|
| Ultra Lite | 4 GB | 500 MiB active, under 100 MiB idle target | 2 | 0 by default, 1 after admission | 1 remote; no resident general LLM | 1 short pipeline, lazy |
| Balanced | 8 GB | 1 GiB active | 4 | 1 | 2 remote or measured local | 1 |
| Performance | 16 GB+ | 2 GiB active | 8 | 2 | 3 within provider quota | 1 |

These are **design caps for validation**, not observed usage or promises. The existing 30–60 MB Core target remains unmeasured. Ultra Lite budgets provisionally reserve 80 MiB for Core/IPC/journal, 120 MiB for voice when active, 220 MiB for one admitted worker, and 80 MiB for caches/burst. Sums are upper envelopes, not simultaneous baseline allocations. Browser cost may exceed the worker allocation and should then be denied or require explicit profile change. Keep queues byte-bounded as well as count-bounded: initial proposal 64 ordinary commands / 2 MiB, 16 control messages / 64 KiB, 32 per worker / 1 MiB, subject to measurement. No unbounded payload or cache.

```mermaid
flowchart LR
    Monitor[OS and process metrics] --> Manager[Resource manager]
    Manager --> Admission[Task admission]
    Manager --> Queues[Bounded queues]
    Manager --> Workers[Worker leases]
    Manager --> Cache[Cache eviction]
    Manager --> Profile[Profile degradation]
```

```mermaid
flowchart TD
    Task[Task estimate] --> Headroom{Memory and CPU headroom?}
    Headroom -->|yes| Reserve[Reserve lease]
    Headroom -->|no| Reclaim[Unload idle and evict cache]
    Reclaim --> Again{Headroom now?}
    Again -->|yes| Reserve
    Again -->|no| Essential{Essential local action?}
    Essential -->|yes| Degrade[Run minimal deterministic path]
    Essential -->|no| Defer[Bounded defer or reject]
```

```mermaid
stateDiagram-v2
    [*] --> Normal
    Normal --> Constrained: sustained pressure
    Constrained --> Critical: reserve exhausted
    Critical --> Constrained: headroom restored
    Constrained --> Normal: stable hysteresis interval
    Critical --> [*]: graceful shutdown only
```

Pressure uses hysteresis to avoid rapid thrashing. Critical mode closes optional admission, unloads idle AI/browser/voice workers, preserves cancellation and durable local reminders, and records why work was deferred. Battery saver or gaming mode reduces background CPU and network concurrency; thermal information is used only if Windows exposes reliable signals. A user foreground request cannot override a hard memory cap.

```mermaid
flowchart LR
    Idle[Idle subsystem] --> Need{Capability requested?}
    Need -->|yes and admitted| Load[Lazy activate]
    Load --> Active[Bounded active lease]
    Active --> Quiet{Idle timeout or pressure?}
    Quiet -->|yes| Unload[Release memory and handles]
    Unload --> Idle
```

```mermaid
flowchart TB
    Four[Ultra Lite: 4 GB system] --> C1[Two active tasks]
    Eight[Balanced: 8 GB system] --> C2[Four active tasks]
    Sixteen[Performance: 16 GB+ system] --> C3[Eight active tasks]
    C1 --> Measured[All caps require measurement]
    C2 --> Measured
    C3 --> Measured
```

Measure private working set, private commit, peak process-tree commit, CPU, handles, startup, idle wakeups, task latency and stop latency on Windows 10/11 x64 with 4/8/16 GB profiles. Include OS baseline and competing-app memory separately. Record p50/p95 and worst observed under repeatable workload and power state. Future acceptance requires pressure, queue saturation, worker peak, sleep and cancellation benchmarks. See [budget overview](../../performance/RESOURCE_BUDGETS.md), [degraded mode](OFFLINE_AND_DEGRADED_MODE.md) and [ADR-0021](../../decisions/ADR-0021.md).
