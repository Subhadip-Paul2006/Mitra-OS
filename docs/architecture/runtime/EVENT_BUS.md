# Internal event bus

**Status: PROPOSED.** Typed, bounded communication among Mitra Core components. The bus is not an authorization bypass or universal broadcast. [Interactive routing view](../visuals/phase-02/event-routing.html).

## Message classes and envelope

| Class | Meaning | Candidate transport | Durable? |
|---|---|---|---|
| Command | Request one capability action | Bounded `mpsc` or direct call | Journal before effect |
| Event | Fact after state change | Journal plus subscriber projection | State/effect events yes |
| Query and response | Bounded read | Direct call plus `oneshot` | Usually no |
| Notification | User delivery intent | Durable outbox | Until acknowledged or expired |
| Health | Latest condition | `watch` | Snapshot only |

```mermaid
flowchart LR
    Producer[Producer] --> Classify{Class}
    Classify -->|command| Queue[Bounded single consumer]
    Classify -->|state event| Journal[(Journal)]
    Classify -->|health| Latest[Latest value]
    Classify -->|query| Direct[Direct response]
    Queue --> Consumer[Capability owner]
    Journal --> Consumer
```

An envelope carries `message_id`, `schema_version`, `kind`, `created_at`, optional `expires_at`, `correlation_id`, optional `causation_id`, `origin`, fixed `priority_class`, and a bounded typed payload or reference. Effectful commands also carry task and attempt IDs plus an authorization receipt reference. It excludes credentials and unnecessary sensitive text. The router validates size, version, origin, TTL and class.

```mermaid
sequenceDiagram
    participant P as Producer
    participant R as Router
    participant J as Journal
    participant C as Consumer
    P->>R: Typed command with correlation
    R->>R: Validate version, size, origin, expiry
    R->>J: Commit durable intent if effectful
    J-->>R: Commit receipt
    R->>C: Enqueue within capacity
    C-->>R: Result referencing message ID
```

## Delivery, order and pressure

Per task attempt, the journal serializes transitions. Across tasks and subscribers there is no global order. In-memory delivery is at most once after acceptance. Crash recovery may reconstitute durable intent for at least once processing **only when replay is safe**. Consumers deduplicate by stable message or effect key. Disposable fan-out telemetry may drop on lag; state must be re-read from its owner. Subscriptions close on cancellation or shutdown. Tokio documents bounded `mpsc` backpressure and distinct `broadcast`, `watch` and `oneshot` semantics in its [synchronization reference](https://docs.rs/tokio/latest/tokio/sync/).

```mermaid
flowchart TD
    New[New message] --> Valid{Valid and unexpired?}
    Valid -->|no| Reject[Reject and audit]
    Valid -->|yes| Space{Capacity available?}
    Space -->|yes| Accept[Accept]
    Space -->|no| Control{Stop or shutdown?}
    Control -->|yes| Reserve[Reserved bounded control lane]
    Control -->|no| Wait{Deadline permits wait?}
    Wait -->|yes| Bounded[Wait bounded time]
    Wait -->|no| Busy[Return busy]
```

The reserved control lane has its own cap and cannot depend on the saturated ordinary queue. Fixed priority classes have per-origin admission quotas and aging. No unbounded channel is proposed.

```mermaid
flowchart LR
    Intent[Command intent] --> Effect{Effectful?}
    Effect -->|yes| Durable[(Task journal)]
    Effect -->|no| Transient[Transient queue]
    Durable --> Dispatch[Dispatch]
    Transient --> Dispatch
    Dispatch --> Fact[Result event]
    Fact --> Record{State or effect?}
    Record -->|yes| Durable
    Record -->|no| Observer[Best effort observer]
```

Malformed messages are rejected without panic; failed subscribers detach; journal failure closes effectful admission. Future acceptance requires saturation, expiry, duplicate, ordering, version and crash-replay tests. See [lifecycle](TASK_LIFECYCLE.md), [recovery](PERSISTENCE_AND_RECOVERY.md), [security](RUNTIME_SECURITY.md) and [ADR-0017](../../decisions/ADR-0017.md).
