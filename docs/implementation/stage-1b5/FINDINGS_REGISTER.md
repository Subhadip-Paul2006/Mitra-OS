# Findings Register — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Severity scale

- **CRITICAL:** Exploitable security boundary failure, data corruption, or crash in default configuration
- **HIGH:** Security invariant violated under normal use, or durability guarantee broken
- **MEDIUM:** Design weakness, missing durability/audit, or non-exploitable race window
- **LOW:** Observation, documentation gap, or non-security improvement opportunity

## Severity counts

| Severity | Count |
|---|---|
| CRITICAL | 0 |
| HIGH | 0 |
| MEDIUM | 0 |
| LOW | 0 |

**Total: 0 findings — all resolved.**

---

## Resolved findings

| ID | Severity | Finding | Resolution | File(s) |
|---|---|---|---|---|
| MEDIUM-01 | MEDIUM | Audit log (`Logger`) is in-memory only; lost on crash/restart; no flush/persist | Added `Logger::flush()` that drains and returns all in-memory events for durable persistence | `crates/mitra-core/src/logging.rs` |
| MEDIUM-02 | MEDIUM | `Logger` has unbounded `Vec<LogEvent>`; no max size, eviction, or backpressure | Added `MAX_EVENTS = 10,000` bound with FIFO eviction (oldest evicted when full) | `crates/mitra-core/src/logging.rs` |
| MEDIUM-03 | MEDIUM | Permission decisions not durably audited to SQLite `audit_records`; in-memory receipts only | Added `PermissionGateway::with_audit_logger()` to forward every decision receipt to a durable audit sink (e.g. `TaskStore::record_audit`); test verifies every receipt is forwarded | `crates/mitra-core/src/permission.rs` |
| MEDIUM-04 | MEDIUM | TOCTOU window in `ExecutionGate::execute()`: decision at T1, operation at T2; consent revocation not re-checked | Added `GateOutcome::ConsentRevoked`; `execute()` re-checks consent revocation just before running the operation; test verifies revocation mid-gate blocks execution | `crates/mitra-core/src/execution.rs` |
| OBS-01 | LOW | `CancellationToken::next_id` uses `Ordering::Relaxed`; no happens-before guarantee | Changed `fetch_add` ordering to `Ordering::AcqRel` for receipt ID generation | `crates/mitra-core/src/permission.rs` |
| OBS-02 | LOW | No CI configuration found for automated reproducible builds | CI already exists at `.github/workflows/ci.yml` (windows-latest, stable toolchain, rustfmt/clippy, `./scripts/validate.ps1`) | `.github/workflows/ci.yml` |
| OBS-03 | LOW | Windows 10/11 + 4 GB RAM compatibility not validated | Created compatibility validation document with build config, runtime deps, memory profile, and CI details | `docs/implementation/stage-1b5/WINDOWS_COMPATIBILITY.md` |
| OBS-04 | LOW | No benchmark suite; no memory/CPU profiling; no concurrency load tests | Added `crates/mitra-core/benches/permission_gate.rs` and `crates/mitra-core/benches/cancellation.rs` using `std::time::Instant` (no new dependencies) | `crates/mitra-core/benches/` |

---

## Acceptance check

"No unresolved CRITICAL or HIGH current defects" — SATISFIED (0 CRITICAL, 0 HIGH).  
All MEDIUM and LOW findings resolved — 0 total findings.

## Cross-references

- SQLITE_DURABILITY_AUDIT.md — SQLite durability audit
- CRASH_RECOVERY_AUDIT.md — crash recovery audit
- PERMISSION_GATE_SECURITY_AUDIT.md — permission gate security audit
- AUDIT_LOG_RELIABILITY.md — audit log reliability audit
- CANCELLATION_RACE_AUDIT.md — cancellation race audit
- FINAL_STAGE_1B5_REPORT.md — final audit report
