# Security Findings Register — Stage 1A.5 Closure

## Format

Each finding: ID, severity, classification, component, summary, evidence, exploitability, preconditions, impact, remediation, regression test, status.

Classification:
- **A**: Current implementation defect (must be fixed before Stage 1B)
- **B**: Missing enforcement required before privileged functionality (blocking)
- **C**: Feature intentionally deferred to Stage 1B
- **D**: Future-stage hardening recommendation

Severity: CRITICAL / HIGH / MEDIUM / LOW / INFORMATIONAL

## Findings

### F-01: RevocationStore lock poisoning is fail-open (PG-07)

| Field | Value |
|-------|-------|
| ID | F-01 |
| Severity | MEDIUM |
| Classification | A |
| Component | `crates/mitra-core/src/permission.rs` — `RevocationStore::is_revoked()` |
| Summary | On mutex poison (thread panics while holding revocation lock), `is_revoked()` returns `false`, treating a revoked consent as not revoked. |
| Evidence | `permission.rs:144–149`: `.map(|guard| guard.contains(id)).unwrap_or(false)` |
| Exploitability | Low — requires a thread to panic while holding the `RevocationStore` mutex lock |
| Preconditions | Panic in `revoke()`, `is_revoked()`, or `clear()` while holding the lock |
| Impact | After poison, revoked consents may authorize actions — violates fail-closed principle |
| Remediation | On poison, return `true` (fail closed: treat as revoked) or propagate poison as error |
| Regression test | Test that `is_revoked()` returns `true` after simulated lock poison |
| Status | OPEN |

### F-02: No automatic permission enforcement at execution boundary (PG-06)

| Field | Value |
|-------|-------|
| ID | F-02 |
| Severity | MEDIUM |
| Classification | B |
| Component | `crates/mitra-core/src/permission.rs`, `crates/mitra-core/src/lifecycle.rs` |
| Summary | `PermissionGateway::decide()` is a standalone decision service; no middleware, wrapper, or execution boundary calls it automatically before task admission, lifecycle transitions, or action execution. |
| Evidence | `Task::transition()` never consults the gateway. `TaskTable` has no permission awareness. CLI `permission-demo` calls `decide()` manually. |
| Exploitability | Medium — any code path performing consequential actions without calling `gateway.decide()` bypasses authorization |
| Preconditions | Caller omits `gateway.decide()` call before a consequential action |
| Impact | Unauthorized actions can be performed by simply not invoking the gateway |
| Remediation | Introduce an authorization-aware execution boundary requiring valid `Decision::Allowed` before state transitions or actions |
| Regression test | Test that task admission/lifecycle transition requires a valid gateway decision |
| Status | OPEN |

### F-03: Cancellation is advisory only — no enforcement (LC-09)

| Field | Value |
|-------|-------|
| ID | F-03 |
| Severity | MEDIUM |
| Classification | B |
| Component | `crates/mitra-core/src/cancellation.rs`, `crates/mitra-core/src/lifecycle.rs` |
| Summary | `CancellationToken` has no worker/executor that consults `is_cancelled()`. Token state and task lifecycle state are decoupled — a Running task can have a Confirmed token with no effect. |
| Evidence | No code reads `CancellationToken::is_cancelled()` to stop execution. `Cancelling` lifecycle state exists but nothing enforces it. |
| Exploitability | Medium — a stuck or malicious task can ignore cancellation indefinitely |
| Preconditions | Long-running task that does not poll `is_cancelled()` |
| Impact | No bounded response time for cancellation; no emergency stop enforcement |
| Remediation | Implement an execution boundary (worker/executor) that polls cancellation and transitions lifecycle, with bounded stop deadline |
| Regression test | Test that a Running task transitions to Cancelling/Cancelled when token is requested |
| Status | OPEN |

### F-04: TaskTable in-memory only — no crash recovery (LC-10)

| Field | Value |
|-------|-------|
| ID | F-04 |
| Severity | MEDIUM |
| Classification | C |
| Component | `crates/mitra-core/src/lifecycle.rs` — `TaskTable` |
| Summary | `TaskTable` uses `HashMap<TaskId, Task>` in memory. No persistence, WAL, SQLite, or crash recovery. All task state lost on restart. |
| Evidence | `lifecycle.rs:336–339`: `HashMap<TaskId, Task>`. Documentation: "no persistence is part of Stage 1A". |
| Exploitability | N/A (design limitation, not exploitable) |
| Preconditions | Process restart or crash |
| Impact | All task state lost; no task survives restart |
| Remediation | Implement durable task persistence (SQLite per Phase 04 contract) with crash recovery |
| Regression test | Test task state survives simulated restart |
| Status | OPEN (deferred to Stage 1B) |

### F-05: No scheduler for Scheduled/Queued/Admitted states (LC-11)

| Field | Value |
|-------|-------|
| ID | F-05 |
| Severity | MEDIUM |
| Classification | C |
| Component | `crates/mitra-core/src/lifecycle.rs` |
| Summary | Transition table defines `Scheduled → Queued → Admitted → Running` but no scheduler service drives these transitions. `max_concurrent_tasks` bound (1–1024) is unenforced. |
| Evidence | No scheduler code exists. `TaskTable::transition()` can move tasks manually but nothing auto-admits based on capacity. |
| Exploitability | N/A (design limitation) |
| Preconditions | N/A |
| Impact | Concurrency bound declared but never enforced; tasks cannot be auto-queued |
| Remediation | Implement scheduler service enforcing concurrency bounds |
| Regression test | Test scheduler admits tasks up to `max_concurrent_tasks` and queues beyond |
| Status | OPEN (deferred to Stage 1B) |

### F-06: Logger is in-memory only — no durable audit (CL-03)

| Field | Value |
|-------|-------|
| ID | F-06 |
| Severity | LOW |
| Classification | C |
| Component | `crates/mitra-core/src/logging.rs` — `Logger` |
| Summary | `Logger` stores `Mutex<Vec<LogEvent>>` in memory. `clear()` empties with no persistence. No file output, rotation, or external shipping. |
| Evidence | `logging.rs:34–36`: `Mutex<Vec<LogEvent>>`. |
| Exploitability | N/A (design limitation) |
| Preconditions | Process restart or crash |
| Impact | All log events lost; no durable audit trail for security decisions |
| Remediation | Implement persistent logging with rotation |
| Regression test | Test log events survive simulated restart |
| Status | OPEN (deferred to Stage 1B) |

### F-07: Consent/decision receipt type confusion (PG-03)

| Field | Value |
|-------|-------|
| ID | F-07 |
| Severity | LOW |
| Classification | D |
| Component | `crates/mitra-core/src/permission.rs` |
| Summary | `ReceiptId(u64)` is used for both consent and decision receipts with no type distinction. The gateway does not validate that a revoked ID is actually a consent receipt. |
| Evidence | `ReceiptId(pub u64)` at `permission.rs:27`. `gateway.revoke(&id)` accepts any receipt ID. |
| Exploitability | Low — no authorization bypass possible, but blurs receipt-type boundary |
| Preconditions | N/A |
| Impact | Receipt-type hygiene weak; future refactoring could introduce confusion bugs |
| Remediation | Introduce distinct types for ConsentReceiptId and DecisionReceiptId |
| Regression test | Test that revoking a decision receipt ID does not affect consent validation semantics |
| Status | OPEN (future hardening) |

### F-08: `revoke()` accepts any receipt ID (PG-09)

| Field | Value |
|-------|-------|
| ID | F-08 |
| Severity | LOW |
| Classification | D |
| Component | `crates/mitra-core/src/permission.rs` — `PermissionGateway::revoke()` |
| Summary | `revoke()` delegates to `RevocationStore.revoke()` with no validation that the ID corresponds to a consent receipt. A decision receipt ID can be revoked. |
| Evidence | `permission.rs:362–364`: `pub fn revoke(&self, id: &ReceiptId) { self.revocation.revoke(id); }` |
| Exploitability | None — revoking a decision receipt only causes denial, not authorization |
| Preconditions | N/A |
| Impact | No security impact; receipt-type hygiene issue only |
| Remediation | Add validation that revoked IDs are consent receipts (optional) |
| Regression test | Test that revoking a decision receipt ID still results in denial |
| Status | OPEN (future hardening) |

### F-09: Message text not redacted by logger (CL-02)

| Field | Value |
|-------|-------|
| ID | F-09 |
| Severity | INFORMATIONAL |
| Classification | D |
| Component | `crates/mitra-core/src/logging.rs` — `Logger::log()` |
| Summary | `redact_fields()` redacts field *values* for sensitive keys, but the `message` text is not scanned for secrets. A secret embedded in a free-form message string would be written in plaintext. |
| Evidence | `logging.rs:56`: `fields: Self::redact_fields(fields)` — message is stored as-is. |
| Exploitability | Low — requires a caller to log a secret in the message field |
| Preconditions | Caller passes secret in `message` parameter |
| Impact | Secret leakage in log output |
| Remediation | Optionally scan message text for sensitive patterns |
| Regression test | Test that message text containing sensitive keywords is flagged |
| Status | OPEN (future hardening) |

### F-10: Root tests/ integration tests orphaned — not executed (TD-01)

| Field | Value |
|-------|-------|
| ID | F-10 |
| Severity | LOW |
| Classification | A |
| Component | `tests/cli_smoke.rs`, `tests/foundation_integration.rs`, `tests/adversarial_security.rs` (root) |
| Summary | Test files under workspace-root `tests/` are not discovered by Cargo. CLI smoke tests and foundation integration tests do not execute. |
| Evidence | `cargo test --workspace -- --list` shows only 4 suites (29 unit + 9 adversarial). Root tests/ files absent. |
| Exploitability | N/A (test coverage gap) |
| Preconditions | N/A |
| Impact | CLI behavior (unknown command, no-args usage, version, foundation-status, config, demos) not verified by executed tests |
| Remediation | Relocate orphaned tests into crate `tests/` directories or register explicit `[[test]]` targets |
| Regression test | `cargo test --workspace -- --list` includes CLI smoke tests |
| Status | OPEN |

### F-11: Cancellation from Created state transitions directly to Cancelling (LC-12)

| Field | Value |
|-------|-------|
| ID | F-11 |
| Severity | INFORMATIONAL |
| Classification | D |
| Component | `crates/mitra-core/src/lifecycle.rs` — `allowed_transitions(Created)` |
| Summary | `Created` state permits transition to `Cancelling`, bypassing all intermediate states. Cancellation is orthogonal to task state by design, but may be surprising. |
| Evidence | `lifecycle.rs:117`: `TaskState::Created => &[TaskState::Validating, TaskState::Cancelling]` |
| Exploitability | None — design decision |
| Preconditions | N/A |
| Impact | Task can be cancelled before admission or start |
| Remediation | Document cancellation-before-admission semantics clearly |
| Regression test | `cancellation_before_task_start` already covers this (passes) |
| Status | DOCUMENTED |

### F-12: Cancellation token state and task lifecycle state decoupled (LC-13)

| Field | Value |
|-------|-------|
| ID | F-12 |
| Severity | LOW |
| Classification | D |
| Component | `crates/mitra-core/src/cancellation.rs`, `crates/mitra-core/src/lifecycle.rs` |
| Summary | `CancellationToken` and `TaskState` are separate concepts with no linkage. A task's `Cancelling` state does not set any `CancellationToken`, and a token's `Confirmed` state does not affect any task. |
| Evidence | No code connects `CancellationToken` to `Task` or `TaskState`. |
| Exploitability | None — design gap |
| Preconditions | N/A |
| Impact | No coordination between token-based and lifecycle-based cancellation |
| Remediation | Link token state to lifecycle state in execution boundary |
| Regression test | Test token Confirmed → task Cancelling (requires execution boundary first) |
| Status | OPEN (future hardening) |

## Summary Table

| Severity | Count | Findings |
|----------|-------|----------|
| CRITICAL | 0 | — |
| HIGH | 0 | — |
| MEDIUM | 5 | F-01, F-02, F-03, F-04, F-05 |
| LOW | 3 | F-06, F-07, F-08, F-12 |
| INFORMATIONAL | 2 | F-09, F-11 |

| Classification | Count | Findings |
|----------------|-------|----------|
| A (current defect) | 3 | F-01, F-02, F-10 |
| B (missing enforcement) | 2 | F-02, F-03 |
| C (deferred to Stage 1B) | 4 | F-04, F-05, F-06 |
| D (future hardening) | 4 | F-07, F-08, F-09, F-11, F-12 |

**Note**: F-02 appears in both A and B classifications — it is a current defect (missing enforcement code) and also a missing enforcement boundary.

**No CRITICAL or HIGH findings.** All MEDIUM findings are either current defects (F-01, F-10) or missing enforcement required before privileged functionality (F-02, F-03).