# Audit Log Reliability Audit — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Source inspected

- `crates/mitra-core/src/logging.rs` — `Logger`, `LogEvent`, `LogLevel`, `LogEntry`
- `crates/mitra-core/src/persistence.rs` — `record_audit(AuditPayload, clock) -> u64`, `list_audit_records()`, `AuditRecord`, `AuditPayload`, `audit_records` table
- `crates/mitra-core/src/error.rs` — `MitraError::Logging`, `MitraResult`
- `crates/mitra-core/tests/` — foundation integration and adversarial security tests

## What the audit log covers

The `Logger` maintains an in-memory `Mutex<Vec<LogEvent>>` of `LogEvent` records:

```text
LogEvent { timestamp_ms: u64, level: LogLevel, target: String, event: String, fields: Vec<(String, String)> }
```

`LogLevel::Debug | Info | Warn | Error | Critical`. Sensitive field redaction applies to keys matching `secret|token|password|key|credential` (case-insensitive substring match).

## Durability

**Finding MEDIUM-01:** All log events live only in memory (`Mutex<Vec<LogEvent>>`). There is no flush, no file append, no SQLite persistence, and no WAL sync. On process crash or restart, the entire audit log is lost. The `Logger` struct has no `flush()`, `persist()`, or `write_to_disk()` method.

**Finding MEDIUM-02:** `Logger` has no bounded queue. `events: Mutex<Vec<LogEvent>>` grows without bound under sustained logging. No max size, no eviction, no backpressure. On a long-running process this is unbounded memory growth against the 4 GB RAM constraint.

## Audit record persistence (SQLite)

`TaskStore` maintains an `audit_records` table:

```sql
CREATE TABLE IF NOT EXISTS audit_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id TEXT NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    outcome TEXT NOT NULL,
    occurred_at TEXT NOT NULL,
    details TEXT
);
```

`record_audit(&mut self, payload: AuditPayload, clock: &dyn Clock) -> MitraResult<u64>` inserts one row inside a `BEGIN IMMEDIATE` transaction and returns the new row id. `list_audit_records()` returns all rows ordered by id. Verified by 2 audit tests in `persistence.rs` (`audit_record_persistence`, `audit_record_retrieval`).

## Audit persistence coverage

`record_audit` is called from:
- `transition_internal` — state transitions (via `transition` / `transition_cas`)
- `request_cancellation` — cancellation requests
- `acknowledge_cancellation` — cancellation acknowledgements

`record_audit` is NOT called from:
- `PermissionGateway::decide` — authorization decisions (in-memory receipts only)
- `ExecutionGate::execute` — permission-gated execution
- `Logger::log` — structured log events

**Finding MEDIUM-03 (cross-ref):** Permission decisions are not durably audited. See PERMISSION_GATE_SECURITY_AUDIT.md.

## Transaction durability

`record_audit` uses `BEGIN IMMEDIATE` transactions with the connection's default commit behavior (autocommit on `conn.execute(...)` returning). No explicit `PRAGMA synchronous`, no `PRAGMA journal_mode` set inside `record_audit` — the connection is opened once in `init_schema` with WAL and synchronous NORMAL (see SQLITE_DURABILITY_AUDIT.md). Transactions are not wrapped in an explicit `COMMIT` beyond rusqlite's `Transaction::commit()` semantics.

## Error handling

`Logger::log` returns `MitraResult<()>` and wraps `Mutex` lock poison as `MitraError::Logging`. Fail-closed on lock poisoning: if the log mutex is poisoned, logging fails with an error rather than silently dropping.

## Concurrency

`Logger` uses `Mutex<Vec<LogEvent>>`. Concurrent log calls are serialized. No lock ordering issue with `TaskStore` because `Logger` and `TaskStore` are independent; `record_audit` does not call `Logger::log`.

## Verdict

**Audit log reliability: PARTIAL.** SQLite `audit_records` table is durable for state-transition and cancellation events within transactions. In-memory `Logger` is not durable (lost on crash/restart), unbounded (no queue bound), and permission decisions are not audited to SQLite at all. Two findings (MEDIUM-01 durability, MEDIUM-02 unbounded growth) plus cross-reference MEDIUM-03.
