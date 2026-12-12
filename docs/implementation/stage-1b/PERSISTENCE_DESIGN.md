# Persistence Design — Stage 1B

## 1. Database Ownership

`mitra-core` owns the SQLite persistence layer. The `mitra` CLI binary consumes it through public APIs only. No other crate may open or query the database directly.

## 2. Database Path

The database file lives at `<data_directory>/mitra.db`, where `data_directory` comes from `AppConfig` (default `.mitra/data`). The directory is created on first open if missing. The database file name is fixed: `mitra.db`.

## 3. Schema Versioning

A `schema_meta` table tracks schema version:

| Column | Type | Meaning |
|---|---|---|
| key | TEXT PRIMARY KEY | e.g. `schema_version` |
| value | TEXT | current schema version string |

Initial schema version: `1`. Migrations are additive `CREATE TABLE` / `ALTER TABLE` statements wrapped in a transaction, keyed by schema version. No destructive migrations in Stage 1B.

## 4. Task Table

| Column | Type | Nullable | Meaning |
|---|---|---|---|
| id | INTEGER PRIMARY KEY | No | TaskId (u64) |
| state | TEXT | No | TaskState string |
| version | INTEGER | No | StateVersion (u64) |
| generation | INTEGER | No | AttemptGeneration (u64) |
| reason | TEXT | No | Reason for last transition |
| created_at_ms | INTEGER | No | Timestamp of creation |
| updated_at_ms | INTEGER | No | Timestamp of last transition |
| cancellation_requested_at_ms | INTEGER | Yes | When cancellation was requested |
| cancellation_confirmed_at_ms | INTEGER | Yes | When cancellation was confirmed |
| cancellation_reason | TEXT | Yes | Reason for cancellation request |
| recovery_required | INTEGER | No (0/1) | Whether recovery is required after crash |
| recovery_reason | TEXT | Yes | Reason recovery is required |
| recovered_at_ms | INTEGER | Yes | When recovery was performed |

## 5. Task State Transition Journal

Each transition is journaled for audit and recovery:

| Column | Type | Nullable | Meaning |
|---|---|---|---|
| id | INTEGER PRIMARY KEY | No | Auto-increment |
| task_id | INTEGER | No | FK to tasks.id |
| from_state | TEXT | Yes | Previous state (NULL for creation) |
| to_state | TEXT | No | New state |
| version | INTEGER | No | StateVersion after transition |
| generation | INTEGER | No | AttemptGeneration after transition |
| timestamp_ms | INTEGER | No | Transition timestamp |
| reason | TEXT | No | Transition reason |

Index on `task_id` for lookup by task.

## 6. Transaction Boundaries

Every state transition is a single SQLite transaction:

```
BEGIN IMMEDIATE;
  -- validate current state/version/generation
  -- insert journal row
  -- update task row
COMMIT;
```

`BEGIN IMMEDIATE` acquires a write lock upfront, serializing concurrent writers and avoiding `database is locked` errors under contention. On any validation failure, `ROLLBACK` and return `Err`.

## 7. Atomic State Changes

- **Create task**: INSERT into `tasks` + INSERT one journal row (`from_state` NULL).
- **Update task state**: read current row, validate transition table, validate version/generation match (CAS), UPDATE task row, INSERT journal row.
- **Compare-and-swap transition**: same as update, but reject if observed `version`/`generation` no longer matches.
- **Persist cancellation**: transition to `Cancelling`, set cancellation metadata columns.
- **List tasks by state**: SELECT where `state = ?`.

## 8. Error Handling

Database errors map to `MitraError`:

- `MitraError::Io` — I/O errors opening or accessing the database file
- `MitraError::Lifecycle` — invalid transitions, stale CAS, terminal-state protection
- `MitraError::NotFound` — task id not found

No silent state loss: every mutation either commits fully or rolls back. No orphaned partial writes.

## 9. Concurrency

SQLite in WAL mode with `BEGIN IMMEDIATE` for writers. Multiple readers may proceed concurrently. Writers are serialized. The in-memory `TaskTable` from Stage 1A is retained for non-durable use; the SQLite layer is the durable path for Stage 1B.

## 10. No Secrets in Plaintext

The database stores only task metadata (state, version, timestamps, reasons). No credentials, tokens, API keys, or health data are stored in task records.

## 11. Dependency

Requires the `rusqlite` crate (SQLite bindings, bundled SQLite via `bundled` feature). Justification: SQLite is the standard embedded, serverless, zero-configuration relational database; it satisfies the "durable local state" requirement without introducing a network service, external dependency at runtime, or ORM. The `bundled` feature compiles SQLite from C source, avoiding a separate system SQLite installation (important for the Windows target with no mandatory WSL/Docker/Node/Python).

**Approval needed:** `rusqlite` must be added to `crates/mitra-core/Cargo.toml` before implementation can proceed.

## Cross-refs

[[TEST_REPORT]], [[RECOVERY_CONTRACT]], [[PERMISSION_ENFORCEMENT]], [[AUDIT_PERSISTENCE]]
