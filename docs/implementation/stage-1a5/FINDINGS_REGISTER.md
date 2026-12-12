# Findings Register — Stage 1A.5 Security Review

## Format

Each finding entry: ID, severity, category, summary, affected component, evidence, disposition, and cross-references.

Severity levels: `critical`, `high`, `medium`, `low`, `info`.

Disposition values: `accepted` (by design, no change), `remediated` (fixed), `pending` (requires action before Stage 1B), `documented` (recorded for awareness).

## Findings

### F-01: Independent review unavailable

| Field | Value |
|-------|-------|
| ID | F-01 |
| Severity | info |
| Category | process |
| Summary | Independent review agent failed twice (502 API errors); no independent validation received |
| Affected component | Review process |
| Evidence | Two independent review spawn attempts both returned `502: Protected native Gemini state cannot be replayed on another upstream protocol` |
| Disposition | documented |
| Cross-references | [INDEPENDENT_SECURITY_REVIEW.md](./INDEPENDENT_SECURITY_REVIEW.md), [FINAL_STAGE_1A5_REPORT.md](./FINAL_STAGE_1A5_REPORT.md) |

### F-02: Workspace-root tests/ integration tests previously not discovered

| Field | Value |
|-------|-------|
| ID | F-02 |
| Severity | low |
| Category | test-coverage |
| Summary | Integration tests in workspace-root `tests/` directory were not run by `cargo test` in earlier validation; adversarial tests were placed in `crates/mitra-core/tests/` then moved to root `tests/` where they are discovered |
| Affected component | Test infrastructure |
| Evidence | `cargo test --workspace` now discovers and runs `tests/adversarial_security.rs` (5 tests, all passing) |
| Disposition | remediated |
| Cross-references | [ADVERSARIAL_TEST_REPORT.md](./ADVERSARIAL_TEST_REPORT.md) |

### F-03: Task table is in-memory only; no crash recovery

| Field | Value |
|-------|-------|
| ID | F-03 |
| Severity | medium |
| Category | reliability |
| Summary | `TaskTable` stores all task state in memory; no persistence, no crash recovery for task state |
| Affected component | `crates/mitra-core/src/lifecycle.rs` |
| Evidence | `TaskTable` uses in-memory storage; no file or database backend |
| Disposition | pending |
| Cross-references | [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md), [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md) |

### F-04: No scheduler implementation for Queued/Scheduled states

| Field | Value |
|-------|-------|
| ID | F-04 |
| Severity | medium |
| Category | reliability |
| Summary | `Queued` and `Scheduled` task states are defined in the state machine but no scheduler service exists to advance tasks through them |
| Affected component | `crates/mitra-core/src/lifecycle.rs` |
| Evidence | State machine defines `Scheduled → Queued → Admitted` but no scheduler code implements these transitions |
| Disposition | pending |
| Cross-references | [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md), [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md) |

### F-05: Cancellation is advisory only; no enforcement

| Field | Value |
|-------|-------|
| ID | F-05 |
| Severity | medium |
| Category | security |
| Summary | `CancellationToken` requests are advisory — tasks must poll `is_cancelled()`; no automatic preemption or enforcement |
| Affected component | `crates/mitra-core/src/cancellation.rs` |
| Evidence | `CancellationToken` has no mechanism to forcibly stop a task; `is_cancelled()` must be checked by the task itself |
| Disposition | pending |
| Cross-references | [CANCELLATION_AUDIT.md](./CANCELLATION_AUDIT.md), [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md) |

### F-06: Logger is in-memory only; no file output or rotation

| Field | Value |
|-------|-------|
| ID | F-06 |
| Severity | low |
| Category | observability |
| Summary | `Logger` stores events in `Mutex<Vec<LogEvent>>`; no file output, rotation, compression, or external shipping |
| Affected component | `crates/mitra-core/src/logging.rs` |
| Evidence | Logger holds `Mutex<Vec<LogEvent>>` in memory; `clear()` empties the buffer with no persistence |
| Disposition | pending |
| Cross-references | [CONFIG_LOGGING_ERROR_AUDIT.md](./CONFIG_LOGGING_ERROR_AUDIT.md) |

### F-07: Permission gateway lacks automatic enforcement

| Field | Value |
|-------|-------|
| ID | F-07 |
| Severity | medium |
| Category | security |
| Summary | `PermissionGateway::decide()` must be explicitly called by callers before consequential actions; no automatic enforcement wrapper or middleware exists |
| Affected component | `crates/mitra-core/src/permission.rs` |
| Evidence | Gateway is a standalone decision service; no enforcement at task admission, lifecycle transition, or action execution boundaries |
| Disposition | pending |
| Cross-references | [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md), [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md) |

### F-08: No ADR marked ACCEPTED; PHASE const = 1

| Field | Value |
|-------|-------|
| ID | F-08 |
| Severity | info |
| Category | governance |
| Summary | No Architecture Decision Record is marked `ACCEPTED`; the phase constant remains `PHASE = 1` throughout Stage 1A |
| Affected component | Governance / documentation |
| Evidence | `crates/mitra-core/src/lib.rs` defines `PHASE = 1`; ADR-0028 through ADR-0057 are all proposed, none accepted |
| Disposition | accepted (by design — Stage 1A is foundation only) |
| Cross-references | [FINAL_STAGE_1A5_REPORT.md](./FINAL_STAGE_1A5_REPORT.md) |

## Summary

| Severity | Count |
|----------|-------|
| critical | 0 |
| high | 0 |
| medium | 4 (F-03, F-04, F-05, F-07) |
| low | 2 (F-02, F-06) |
| info | 2 (F-01, F-08) |

| Disposition | Count |
|-------------|-------|
| accepted | 1 (F-08) |
| remediated | 1 (F-02) |
| pending | 5 (F-03, F-04, F-05, F-06, F-07) |
| documented | 1 (F-01) |

**No critical or high-severity findings.** All medium-severity findings are architectural limitations of the Stage 1A foundation (in-memory storage, no scheduler, advisory cancellation, no enforcement wrapper) that must be addressed in Stage 1B with proper security design.

## Cross-References

- [PERMISSION_GATEWAY_AUDIT.md](./PERMISSION_GATEWAY_AUDIT.md)
- [TASK_LIFECYCLE_AUDIT.md](./TASK_LIFECYCLE_AUDIT.md)
- [CANCELLATION_AUDIT.md](./CANCELLATION_AUDIT.md)
- [CONFIG_LOGGING_ERROR_AUDIT.md](./CONFIG_LOGGING_ERROR_AUDIT.md)
- [ADVERSARIAL_TEST_REPORT.md](./ADVERSARIAL_TEST_REPORT.md)
- [STAGE_1B_SECURITY_REQUIREMENTS.md](./STAGE_1B_SECURITY_REQUIREMENTS.md)
- [FINAL_STAGE_1A5_REPORT.md](./FINAL_STAGE_1A5_REPORT.md)