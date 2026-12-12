# Source Security Audit — Direct Code Inspection

This audit reviews every foundation module directly from source, not from prior reports.

## Modules Audited

| Module | File | Lines |
|--------|------|-------|
| Error handling | `crates/mitra-core/src/error.rs` | 1–54 |
| Configuration | `crates/mitra-core/src/config.rs` | 1–137 |
| Logging | `crates/mitra-core/src/logging.rs` | 1–165 |
| Permission gateway | `crates/mitra-core/src/permission.rs` | 1–534 |
| Task lifecycle | `crates/mitra-core/src/lifecycle.rs` | 1–599 |
| Cancellation | `crates/mitra-core/src/cancellation.rs` | 1–184 |
| Crate root | `crates/mitra-core/src/lib.rs` | 1–35 |
| CLI | `apps/mitra/src/main.rs` | 1–263 |

## Workspace Lint Configuration (verified from Cargo.toml)

| Lint | Setting | Effect |
|------|---------|--------|
| `unsafe_code` | `forbid` | No `unsafe` blocks permitted anywhere |
| `unwrap_used` | `deny` | No `.unwrap()` on `Result` or `Option` in production or test code |
| `expect_used` | `deny` | No `.expect()` calls permitted |

All three lints are workspace-wide and apply to `mitra-core` and `mitra` equally. Zero external dependencies — `std` only.

## Per-Module Findings

### error.rs — MitraError

- Typed enum with 8 variants: `Lifecycle`, `Permission`, `Cancellation`, `Config`, `Logging`, `Io`, `InvalidInput`, `NotFound`.
- Each variant carries structured context (operation, reason, action, key, kind, id).
- `MitraResult<T> = Result<T, MitraResult>` type alias used consistently.
- `From<std::io::Error>` implemented, converting to `MitraError::Io`.
- No `unwrap`/`expect` in production code.
- Error `Display` impl does not embed secrets or sensitive values.
- **Assessment**: Sound. Explicit, typed, auditable error handling.

### config.rs — AppConfig

- Fields: `max_concurrent_tasks` (u32), `default_task_timeout_ms` (u64), `data_directory` (String), `log_level` (String), `enable_audit_log` (bool).
- Defaults: 4, 30_000, ".mitra/data", "info", true.
- `validate()` rejects: max_concurrent_tasks == 0, > 1024, timeout == 0, empty data_directory, invalid log level.
- `with_max_concurrent_tasks()` applies override then re-validates.
- All validation errors return `MitraError::Config` with key and reason.
- **Assessment**: Sound. Bounds are appropriate for 4 GB target. No insecure defaults.

### logging.rs — Logger

- `SENSITIVE_KEYS`: password, passwd, secret, token, api_key, apikey, access_token, private_key, credential, authorization.
- `redact_fields()` performs case-insensitive substring match on key names; replaces matching values with `[REDACTED]`.
- Only field values are redacted, not message text.
- `Mutex<Vec<LogEvent>>` in-memory storage; `log()`, `events()`, `clear()`, `len()`, `is_empty()`.
- Lock poisoning handled with `unwrap_or_default()` / `unwrap_or(true)` — on poison, degrades gracefully rather than panicking.
- **Assessment**: Sound for in-memory stage. Redaction applies to keys only, not message text — a secret embedded in a free-form message string would not be redacted (limitation, not defect).

### permission.rs — PermissionGateway

- `DenyAllPolicy`: denies every `(action, scope)` unconditionally.
- `RestrictedPolicy`: allow-list of exact `(ActionId, ResourceScope)` pairs; no wildcards, no pattern matching.
- `RevocationStore`: `Mutex<HashSet<ReceiptId>>`; `revoke()`, `is_revoked()`, `clear()`.
- `PermissionGateway<P: PermissionPolicy>`: validates context, checks revocation before policy, stamps receipts, records audit entries.
- `ReceiptId` assigned from `AtomicU64` starting at 1, `Ordering::Relaxed`.
- `PermissionContext`: actor, capability, target, expiry_ms, consent_receipt_id.
- `Decision` enum: `Allowed { receipt }`, `Denied { receipt, denial }`, `ApprovalRequired { receipt }`.
- `validate_context()` rejects empty actor/capability/target and expired consent.
- `revoke()` on gateway delegates to `RevocationStore.revoke()` — any receipt ID can be revoked, not just consent receipts.
- Lock poisoning on `RevocationStore` and `RestrictedPolicy` uses `unwrap_or(false)` / `unwrap_or_default()` — on poison, silently treats as not revoked / not permitted.
- **Assessment**: Default-deny and revocation-before-policy are correctly implemented. No automatic enforcement at execution boundary — callers must explicitly invoke `decide()`.

### lifecycle.rs — TaskState Machine

- 19 states: Created, Validating, AwaitingAuthorization, Scheduled, Queued, Admitted, Running, Waiting, RetryScheduled, RecoveryRequired, Cancelling, Cancelled, Succeeded, Failed, TimedOut, Expired.
- Terminal states: Cancelled, Succeeded, Failed, TimedOut, Expired — no exits.
- `allowed_transitions()` defines the complete transition table.
- `transition()` validates against table, increments version, increments generation on entry to Running.
- `transition_cas()` compares version and generation before delegating to `transition()`.
- `request_cancellation()` transitions to Cancelling (idempotent: AlreadyCancelling if already Cancelling).
- `acknowledge_cancellation()` transitions to Cancelled (certain) or RecoveryRequired (uncertain).
- `TaskTable`: `HashMap<TaskId, Task>` in-memory; insert/get/get_mut/transition/transition_cas/len/is_empty/ids.
- `FakeClock`/`SystemClock` implement `Clock` trait.
- **Assessment**: Sound state machine with CAS protection and terminal-state invariants. In-memory only — no persistence.

### cancellation.rs — CancellationToken

- `AtomicU8` state machine: IDLE=0, REQUESTED=1, CONFIRMED=2.
- `request()`: IDLE→REQUESTED, idempotent, rejected if CONFIRMED.
- `confirm()`: REQUESTED→CONFIRMED, idempotent, rejected if not REQUESTED.
- `compare_exchange_weak` loops with `Ordering::AcqRel`/`Ordering::Acquire`.
- `is_cancelled()` true for REQUESTED or CONFIRMED; `is_confirmed()` true only for CONFIRMED.
- No resurrection from CONFIRMED.
- **Assessment**: Race-safe cooperative cancellation. Advisory only — no worker termination or enforcement.

### lib.rs — Crate Root

- `pub const PHASE: u8 = 1;`
- `foundation_status()` returns "Phase 01 foundation; runtime subsystems are not implemented".
- Modules: cancellation, config, error, lifecycle, logging, permission.
- Re-exports: `MitraError`, `MitraResult`.
- **Assessment**: Correct. PHASE remains 1; no runtime activated.

### main.rs — CLI

- Commands: version, foundation-status, config, lifecycle-demo, permission-demo, cancel-demo, help.
- All demos are synthetic; no external tool execution, no AI inference, no Windows hardware control.
- Unknown command exits code 2; no args prints usage and exits code 2.
- `permission-demo` exercises DenyAllPolicy, RestrictedPolicy, scope mismatch, and revocation.
- **Assessment**: Sound thin CLI. No production logic beyond demos.

## Cross-Cutting Observations

1. **No automatic enforcement boundary exists.** `PermissionGateway::decide()` is a standalone decision service. No middleware, wrapper, or execution boundary calls it automatically before task admission, lifecycle transitions, or action execution. Authorization is opt-in by callers.

2. **In-memory only.** `TaskTable`, `Logger`, and `RevocationStore` all hold data in `Mutex<Vec<_>>` or `Mutex<HashMap<_>>`. No persistence, no crash recovery, no durable audit log.

3. **Cancellation is advisory.** `CancellationToken` has no mechanism to stop a worker; the worker must poll `is_cancelled()`.

4. **No scheduler.** `Scheduled`, `Queued`, `Admitted` states exist in the transition table but no scheduler service drives them.

5. **Lock poisoning degrades gracefully.** `RevocationStore.is_revoked()` returns `false` on poison; `RestrictedPolicy` decides as not-permitted on poison. This is fail-closed for policy but fail-open for revocation (a revoked consent could be treated as not-revoked after a panic).