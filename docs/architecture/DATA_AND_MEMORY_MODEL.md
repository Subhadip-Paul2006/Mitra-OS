# Data and memory model

## Scope and status

SQLite is a proposed local store for durable tasks, notes, calendar events and memory metadata. The following ERD is conceptual, not a physical schema or a migration plan. Credentials belong in an OS-backed secret store, outside the ordinary database.

```mermaid
erDiagram
    TASK ||--o{ TASK_EVENT : records
    TASK {
      string id PK
      string state
      string idempotency_key
    }
    TASK_EVENT {
      string id PK
      string task_id FK
      string kind
    }
    NOTE {
      string id PK
      string body
    }
    CALENDAR_EVENT {
      string id PK
      string start_time
      string timezone
    }
    MEMORY_ITEM {
      string id PK
      string sensitivity
      string retention_policy
    }
```

Mitra Tasks would own task and calendar transactions; memory services would own bounded retrieval and retention. Health information requires a separate protected area with explicit deletion and disclosure rules. Connector tokens never enter graph output or model context.

Transactions must persist intent before external effects. On corruption or migration failure, stop writes, preserve recoverable data and present an actionable error. FTS retrieval must cap result count and bytes. Before acceptance, validate Windows locking, backup/restore, migrations, deletion, 4 GB memory use and secret isolation. See [privacy](../security/DATA_PRIVACY.md), [secret management](../security/SECRET_MANAGEMENT.md) and [ADR-0005](../decisions/ADR-0005.md).
