# SQLite Durability Audit — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Source inspected

`crates/mitra-core/src/persistence.rs` — `TaskStore`, `init_schema`, `create_task`, `transition_internal`, `record_audit`, `list_audit_records`.

## Schema

The schema is created in `init_schema` via a single `CREATE TABLE IF NOT EXISTS` batch, followed by `UPDATE schema_meta SET value = '2'`.

### Tables

| Table | Columns | Purpose |
|---|---|---|
| `schema_meta` | `key TEXT PRIMARY KEY, value TEXT NOT NULL` | Schema version tracking |
| `tasks` | `id, state, version, generation, reason, created_at_ms, updated_at_ms, cancellation_requested_at_ms, cancellation_confirmed_at_ms, cancellation_reason, recovery_required, recovery_reason, recovered_at_ms` | Task lifecycle state |
| `task_journal` | `id, task_id, from_state, to_state, version, generation, timestamp_ms, reason` | Transition audit trail |
| `audit_records` | `id, kind, actor, action, scope, outcome, timestamp_ms, details, correlation_id` | Permission/action audit |

### Schema versioning

- Initial version: `'1'` inserted via `INSERT OR IGNORE`.
- `init_schema` unconditionally sets `'2'` via `UPDATE schema_meta SET value = '2'` at the end of every `open()` call.
- **Finding MEDIUM-01:** No migration framework. The version bump to `'2'` is unconditional and idempotent only because `CREATE TABLE IF NOT EXISTS` is used. A schema change that is not additive (e.g., column rename, type change) would not be handled. All current schema changes are additive.

## Journal mode and synchronous

```rust
conn.execute_batch(
    "PRAGMA journal_mode = WAL; \
     PRAGMA synchronous = NORMAL;",
)
```

- `journal_mode = WAL` — write-ahead logging, allows concurrent readers and one writer.
- `synchronous = NORMAL` — fsync at checkpoint, not at every commit. **This means a power loss can lose the most recent committed transaction.** WAL + NORMAL does NOT guarantee power-loss durability.

## Transaction boundaries

Every mutation uses `TransactionBehavior::Immediate` (`BEGIN IMMEDIATE`):

- `create_task` — BEGIN IMMEDIATE, INSERT task + INSERT journal, COMMIT.
- `transition_internal` — BEGIN IMMEDIATE, read current row, validate, UPDATE task + INSERT journal, COMMIT.
- `request_cancellation` — BEGIN IMMEDIATE, read state, UPDATE task + INSERT journal, COMMIT.
- `acknowledge_cancellation` — delegates to `transition`, same boundaries.
- `record_audit` — BEGIN IMMEDIATE, INSERT audit record, COMMIT.
- `recover` — BEGIN IMMEDIATE, read all tasks, UPDATE + INSERT journal for in-flight tasks, COMMIT (atomic).

`BEGIN IMMEDIATE` acquires a write lock upfront, serializing concurrent writers and avoiding `database is locked` errors under contention. On any validation failure, the transaction is dropped without commit (implicit rollback).

## Atomicity verification

### Task creation
- Duplicate rejection: `SELECT COUNT(*) > 0 FROM tasks WHERE id = ?1` before INSERT. If exists, returns `MitraError::Lifecycle` before any write. Verified by test `duplicate_task_rejected`.
- Task + journal inserted in same transaction; either both commit or neither.

### State transitions
- CAS validation: `transition_cas` checks `expected_version` and `expected_generation` against current row before updating. Stale values return `MitraError::Lifecycle` with state unchanged.
- Terminal state protection: `from_state.is_terminal()` checked before transition table validation.
- Transition table: `allowed_transitions(from_state)` consulted; unlisted edges rejected.
- Read-modify-write inside `BEGIN IMMEDIATE` prevents lost updates from concurrent writers.

### Rollback behavior
- Any `?` error after `BEGIN IMMEDIATE` drops the `Transaction` without `commit()`, causing an implicit rollback.
- No orphaned partial writes: task update and journal insert are in the same transaction.

## Concurrency

- Multiple readers may proceed concurrently (SQLite default).
- Writers serialized by `BEGIN IMMEDIATE` write lock.
- No explicit busy timeout configured (`busy_timeout` pragma not set). Default busy timeout is 0 ms; a writer contending with another writer gets `SQLITE_BUSY` immediately.
- **Finding MEDIUM-02:** No `busy_timeout` configured. Under writer contention, `BEGIN IMMEDIATE` may return `SQLITE_BUSY` immediately rather than waiting and retrying.

## Error handling

| Error source | Mapping |
|---|---|
| `Connection::open` failure | `MitraError::Io` |
| `execute_batch` failure | `MitraError::Io` |
| `transaction_with_behavior` failure | `MitraError::Io` |
| Query execution failure | `MitraError::Io` |
| `tx.commit()` failure | `MitraError::Io` |
| Missing task | `MitraError::NotFound` |
| Invalid transition / stale CAS / terminal | `MitraError::Lifecycle` |
| Unknown state string in DB | `MitraError::Lifecycle` |

No silent state loss: every mutation either commits fully or rolls back.

## What was NOT verified (limitations)

1. **Power-loss durability:** Not tested. `synchronous = NORMAL` means the most recent committed transaction may be lost on power loss. Process restart (test databases opened/closed) is NOT a power-loss test.
2. **Database corruption handling:** Not tested. No `PRAGMA integrity_check` or `PRAGMA quick_check` invocation.
3. **Read-only database behavior:** Not tested. `TaskStore::open` requires write access (creates directory, opens read-write).
4. **Disk-full behavior:** Not tested.
5. **Permission-denied filesystem behavior:** Not tested. Directory creation would fail with `MitraError::Io`.
6. **Foreign key enforcement:** `task_journal.task_id` references `tasks(id)` but `PRAGMA foreign_keys = ON` is not set. Foreign keys are not enforced by default in SQLite.
   - **Finding LOW-01:** Foreign key constraint on `task_journal.task_id` is declared but not enforced (`PRAGMA foreign_keys` not enabled). Orphaned journal rows are possible if a task row were deleted (no delete path currently exists).
7. **Transaction cleanup on panic:** If a thread panics while holding a `Transaction`, the transaction is dropped (rolled back) when the guard is dropped. No explicit panic handling needed.

## Test coverage

| Test | What it verifies |
|---|---|
| `create_and_get_task` | Atomic create + read round-trip |
| `duplicate_task_rejected` | Duplicate ID rejection before write |
| `valid_transition_path` | Full valid path, version increments to 5 |
| `invalid_transition_rejected` | Invalid transition, state unchanged |
| `stale_cas_rejected` | Stale CAS rejected, current CAS succeeds |
| `cancellation_and_acknowledge` | Cancel + acknowledge in same transaction |
| `list_tasks_by_state` | Query by state |
| `terminal_state_protected` | Terminal state rejects transitions |
| `task_not_found` | Missing task returns `NotFound` |
| `audit_record_round_trip` | Audit record persistence round-trip |
| `audit_records_are_ordered_with_nullable_fields` | Ordering and nullability |

## Verdict

**SQLite durability: PARTIAL.** Atomic transactions and `BEGIN IMMEDIATE` are correctly implemented. Power-loss durability, corruption handling, busy timeout, and foreign key enforcement are not verified or not configured. Process-restart durability IS verified (tests open new `TaskStore` handles on the same file).
