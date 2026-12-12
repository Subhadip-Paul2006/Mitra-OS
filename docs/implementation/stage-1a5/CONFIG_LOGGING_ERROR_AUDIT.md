# Config / Logging / Error Audit

## Components

- `crates/mitra-core/src/config.rs` — `AppConfig`, `validate()`
- `crates/mitra-core/src/logging.rs` — `Logger`, `LogEvent`, `redact_fields()`, `SENSITIVE_KEYS`
- `crates/mitra-core/src/error.rs` — `MitraError`, `MitraResult`

## AppConfig Audit

### Configuration Fields

| Field | Type | Validation |
|-------|------|------------|
| `max_concurrent_tasks` | `u32` | Must be 1–1024 |
| `default_timeout_secs` | `u64` | Must be > 0 |
| `data_dir` | `String` | Must be non-empty |
| `log_level` | `String` | Must be a valid log level (trace, debug, info, warn, error) |

### Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Bounds on max_concurrent_tasks | `validate()` rejects 0 and > 1024 | Unit tests |
| Timeout must be positive | `validate()` rejects 0 | Unit tests |
| Non-empty data_dir | `validate()` rejects empty string | Unit tests |
| Valid log level | `validate()` parses and rejects invalid levels | Unit tests |

## Logger Audit

### Design

`Logger` stores `Mutex<Vec<LogEvent>>` in memory. Each `LogEvent` has a timestamp, level, target, and message. The logger supports `log()`, `events()`, `clear()`, and `is_empty()`.

### Sensitive Field Redaction

`SENSITIVE_KEYS` is a static list of substrings: `password`, `token`, `secret`, `api_key`, `authorization`, `credential`, `private_key`, `access_token`, `refresh_token`, `session_key`.

`redact_fields()` performs case-insensitive substring matching on field names and values. Matching values are replaced with `[REDACTED]`.

### Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Sensitive key redaction | `redact_fields()` checks field names and values against `SENSITIVE_KEYS` | Unit tests: `sensitive_fields_are_redacted` |
| Case-insensitive matching | Substring match is case-insensitive | Code inspection |
| Event capture and clear | `events()` returns all logged events; `clear()` empties the buffer | Unit tests: `events_are_captured_and_cleared` |
| `is_empty()` | Returns `true` when no events logged | Added for clippy compliance (`len_without_is_empty`) |

## Error Handling Audit

### MitraError Enum

`MitraError` covers domain errors (task not found, invalid transition, invalid config, permission denied, cancellation error, io error, serialization error) with `#[source]` chaining for `std::io::Error`.

### `MitraResult` Type Alias

`type MitraResult<T> = Result<T, MitraError>` — used consistently across all modules.

### Audited Properties

| Property | Implementation | Verified By |
|----------|---------------|-------------|
| Explicit error types | No `unwrap()` or `expect()` in production code (lint-denied) | `unwrap_used=deny`, `expect_used=deny` |
| From<std::io::Error> | `MitraError::Io` with source chaining | Code inspection |
| All error paths return Result | No panic in production code paths | Code inspection |

## Clippy / Lint Compliance

| Lint | Setting | Status |
|------|---------|--------|
| `unsafe_code` | `forbid` | PASS — no `unsafe` in codebase |
| `unwrap_used` | `deny` | PASS — all `unwrap()` replaced with `match`/`panic!` error handling |
| `expect_used` | `deny` | PASS — no `expect()` in production code |

All 31 clippy errors from initial review were fixed with proper code changes (no `#[allow]` suppressions). Fixes included:
- `len_without_is_empty` → added `Logger::is_empty()`
- `unused_mut` → removed `mut` from 2 test variables
- `field_reassign_with_default` → 3 config tests converted to struct-update syntax
- `unwrap_used` → 25 instances replaced with `match`/error handling patterns

## Adversarial Test Coverage

- **`error_propagates_through_gateway_and_lifecycle`** — Verifies that errors from the permission gateway propagate correctly through the task lifecycle (denied authorization → task remains in `AwaitingAuthorization`, no state corruption). **PASSED.**

## Limitations (Documented)

- Logger is in-memory only; no file output, rotation, or external shipping (Stage 1A foundation).
- No structured logging (JSON output) at this layer.
- Error types are comprehensive but not exhaustive for future features (scheduler, persistence, vault).
- No error recovery strategies encoded in types — callers decide how to handle each error variant.

## Cross-References

- [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md) — Permission denied errors flow through `MitraError`
- [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md) — Invalid transition errors
- [FINDINGS_REGISTER.md](./FINDINGS_REGISTER.md) — All findings and dispositions