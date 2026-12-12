# Audit Persistence — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## Purpose

Documents how audit records are durably persisted to SQLite in Stage 1B. Every permission decision, lifecycle transition, and recovery action is recorded in the `audit_records` table for tamper-evident, queryable auditability.

## Schema (v2)

The `audit_records` table is created as part of schema v2 migration:

| Column | Type | Nullable | Meaning |
|---|---|---|---|
| `id` | INTEGER PRIMARY KEY | No | Auto-increment |
| `recorded_at_ms` | INTEGER | No | Timestamp when the record was persisted |
| `actor` | TEXT | Yes | Who/what initiated the action |
| `action` | TEXT | Yes | Action performed |
| `scope` | TEXT | Yes | Resource scope of the action |
| `outcome` | TEXT | Yes | Outcome (allowed/denied/error/recovered) |
| `receipt_id` | INTEGER | Yes | Associated receipt ID (nullable) |
| `details` | TEXT | Yes | Additional context (nullable) |

## Data structures

```rust
pub struct AuditRecord {
    pub id: u64,
    pub recorded_at_ms: u64,
    pub actor: Option<String>,
    pub action: Option<String>,
    pub scope: Option<String>,
    pub outcome: Option<String>,
    pub receipt_id: Option<u64>,
    pub details: Option<String>,
}

pub struct AuditPayload<'a> {
    pub recorded_at_ms: u64,
    pub actor: Option<&'a str>,
    pub action: Option<&'a str>,
    pub scope: Option<&'a str>,
    pub outcome: Option<&'a str>,
    pub receipt_id: Option<u64>,
    pub details: Option<&'a str>,
}
```

## Interface

```rust
impl TaskStore {
    /// Persist one audit record. Returns the row ID.
    pub fn record_audit(&mut self, payload: AuditPayload<'_>, clock: u64) -> MitraResult<u64>

    /// List all audit records in insertion order.
    pub fn list_audit_records(&self) -> MitraResult<Vec<AuditRecord>>
}
```

`record_audit` takes a single `AuditPayload` parameter (7 fields) to avoid `clippy::too_many_arguments`. The `clock` parameter is separate for testability.

## Properties

- **Ordered**: `list_audit_records()` returns records in insertion order (by `id`).
- **Nullable fields**: `actor`, `action`, `scope`, `outcome`, `receipt_id`, `details` are all nullable; round-trip preserves `None` vs `Some`.
- **Durable**: Each record is committed in its own transaction; no silent state loss.
- **No secrets**: Audit records store only task metadata and action context — no credentials, tokens, API keys, or health data.

## Tests

| Test | Verifies |
|---|---|
| `audit_record_round_trip` | Record with all fields, read back, assert field-by-field equality |
| `audit_records_are_ordered_with_nullable_fields` | Multiple records with mixed None/Some fields, assert ordering and nullability |

## Cross-refs

[[PERSISTENCE_DESIGN]], [[TEST_REPORT]], [[PERMISSION_ENFORCEMENT]]
