# Persistent state and crash recovery

**Status: PROPOSED.** SQLite is an embedded transactional candidate, not an installed dependency or created database. Volatile queues, leases and health projections can be rebuilt; task intent, state transitions, attempts, scheduled jobs, pending external actions, recovery records, audit facts and notification delivery need durable ownership. [Interactive recovery view](../visuals/phase-02/recovery-architecture.html). SQLite's [WAL documentation](https://www.sqlite.org/wal.html) informs the candidate, but Windows locking, backup, durability settings and resource use require tests.

```mermaid
erDiagram
    TASK ||--o{ ATTEMPT : has
    TASK ||--o{ TRANSITION : records
    TASK ||--o{ CHECKPOINT : saves
    ATTEMPT ||--o{ PENDING_ACTION : proposes
    PENDING_ACTION ||--o{ RECOVERY_RECORD : reconciles
    TASK ||--o{ AUDIT_EVENT : emits
    TASK ||--o{ NOTIFICATION : delivers
    SCHEDULED_JOB ||--o{ TASK : triggers
```

`TASK` has stable ID, current state/version, parent and deadline. `ATTEMPT` has generation, lease and outcome. `TRANSITION` records before/after state and causation. `PENDING_ACTION` has effect key, target fingerprint, authorization receipt reference, submission phase and outcome. Sensitive payloads are referenced and encrypted or excluded according to [data privacy](../../security/DATA_PRIVACY.md). No actual schema or migration exists.

```mermaid
sequenceDiagram
    participant Owner
    participant Store
    participant Worker
    Owner->>Store: Transaction: state + attempt + pending effect
    Store-->>Owner: Durable commit
    Owner->>Worker: Execute with effect key
    Worker-->>Owner: Provider receipt or unknown
    Owner->>Store: Transaction: outcome + transition + audit
```

The write-ahead intent commit precedes an external effect. It cannot atomically commit with a remote service. A crash between submit and response yields `RecoveryRequired`; reconciliation queries an external receipt/idempotency endpoint if available, otherwise asks the user or operator. Never auto-repeat an email, payment, remote mutation or destructive file action merely because the local outcome is missing.

```mermaid
flowchart TD
    Restart[Restart] --> Integrity{Store readable?}
    Integrity -->|no| Safe[Stop writes; preserve backup; repair]
    Integrity -->|yes| Scan[Scan nonterminal tasks]
    Scan --> Effect{Pending effect uncertain?}
    Effect -->|yes| Reconcile[RecoveryRequired]
    Effect -->|no| Requeue[Revalidate auth and deadline]
    Reconcile --> Result[Record proved outcome or hold]
```

```mermaid
sequenceDiagram
    participant Core
    participant Store
    participant Remote
    Core->>Store: Load interrupted pending action
    Store-->>Core: Effect key and target fingerprint
    Core->>Remote: Query outcome if supported
    alt Proven success
      Remote-->>Core: Receipt
      Core->>Store: Commit Succeeded
    else Proven no effect
      Remote-->>Core: No effect
      Core->>Store: Permit new authorized attempt
    else Unknown
      Core->>Store: Hold RecoveryRequired
    end
```

```mermaid
flowchart TD
    Unknown[External outcome unknown] --> Lookup{Reliable lookup or idempotency?}
    Lookup -->|yes| Query[Query by effect key]
    Query --> Proven{Outcome proved?}
    Proven -->|yes| Record[Record result]
    Proven -->|no| Hold[Hold and notify]
    Lookup -->|no| Hold
```

Retention is category-specific: ephemeral progress can expire quickly; audit and recovery records persist until policy and legal requirements are defined; users can delete their data under the [privacy policy](../../security/DATA_PRIVACY.md). Migrations require backup, version check and rollback plan. Corruption closes effects and preserves recoverable bytes. Future tests must inject crashes at each transaction/effect boundary, duplicate responses, stale leases, corrupt pages and backup restore. See [lifecycle](TASK_LIFECYCLE.md), [offline mode](OFFLINE_AND_DEGRADED_MODE.md), [ADR-0005](../../decisions/ADR-0005.md) and [ADR-0026](../../decisions/ADR-0026.md).
