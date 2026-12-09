# Observability and audit

**Status: PROPOSED.** Structured spans connect IPC request → task → attempt → worker → effect using correlation and causation IDs. Audit facts record authorization decisions, state transitions, helper calls, recovery and notification delivery. Metrics are bounded aggregates; labels never include user content or task IDs.

```mermaid
flowchart LR
    Core[Core spans and counters] --> Redact[Redaction and cardinality cap]
    Worker[Worker status] --> Redact
    Gate[Policy decisions] --> Audit[(Protected audit journal)]
    Redact --> Local[Rotating local diagnostics]
    Redact --> Health[Local health view]
```

```mermaid
sequenceDiagram
    participant CLI
    participant Core
    participant Worker
    participant Store
    CLI->>Core: Request with correlation ID
    Core->>Store: Task and attempt IDs
    Core->>Worker: Context with bounded identifiers
    Worker-->>Core: Result with attempt generation
    Core->>Store: Transition and audit reference
    Core-->>CLI: Status with correlation ID
```

Proposed indicators: readiness, queue count/bytes and saturation, active tasks, resource reservations, process-tree memory/CPU, subsystem health, error rate by category, p50/p95 task and cancellation latency, interrupted/uncertain attempts, reconciliation age, notification failures and log drops. No live telemetry pipeline exists. Local logs rotate by size and age, with default retention proposed at 7 days for diagnostics and a separate user-controlled audit retention policy to be decided. Never log credentials, API/OAuth tokens, raw medical data or unnecessary personal content.

Future acceptance requires redaction fixtures, cardinality and log-size caps, correlation continuity, dropped-log reporting, audit tamper tests and low-resource benchmarks. See [security](RUNTIME_SECURITY.md), [errors](ERROR_HANDLING.md) and [privacy](../../security/DATA_PRIVACY.md).
