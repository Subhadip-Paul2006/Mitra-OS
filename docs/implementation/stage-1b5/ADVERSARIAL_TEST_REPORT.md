# Adversarial Test Report — Stage 1B.5

**Project:** Mitra OS  
**Stage:** 1B.5  
**Date:** 2026-12-11  

## Adversarial tests present

`crates/mitra-core/tests/adversarial_security.rs` — 9 tests:

1. `revoked_consent_denies_all_subsequent_decisions` — after revocation, all decisions are Denied
2. `decision_receipt_id_as_consent_receipt_does_not_bypass` — reusing a revoked decision receipt as consent is denied
3. `cancellation_before_task_start` — cancelling a Created task transitions to Cancelled
4. `cancellation_during_execution` — Running task can be cancelled through request/acknowledge
5. `error_propagates_through_gateway_and_lifecycle` — errors propagate through gateway and lifecycle
6. `receipt_replay_does_not_authorize_different_action` — receipt replay for different action/scope is denied
7. `concurrent_authorization_decision_ids_unique` — unique receipt IDs under concurrency
8. `duplicate_task_id_replaces_previous` — duplicate task ID replaces previous entry
9. `acknowledge_cancellation_without_cancelling_rejected` — acknowledging unrequested cancellation rejected

`crates/mitra-core/tests/foundation_integration.rs` — 2 tests:
1. `end_to_end_task_with_permission_and_cancellation` — full flow: create, permission, execute, cancel
2. `permission_denial_blocks_task_start` — permission denial blocks task start

`apps/mitra/tests/cli_smoke.rs` — 8 CLI smoke tests:
1. `version_smoke`
2. `foundation_status_smoke`
3. `config_smoke`
4. `lifecycle_demo_smoke`
5. `permission_demo_smoke`
6. `cancel_demo_smoke`
7. `unknown_command_errors`
8. `no_args_prints_usage`

`crates/mitra-core/tests/cancellation.rs` — 10 cancellation unit/integration tests

## What the adversarial tests attempt to break

- Revocation bypass via receipt reuse — BLOCKED (fail-closed)
- Decision receipt as consent receipt — BLOCKED
- Cancellation without prior request — BLOCKED
- Error swallowing across gateway/lifecycle — BLOCKED (errors propagate)
- Concurrent duplicate receipt IDs — BLOCKED (unique IDs verified)

## What is NOT covered by adversarial tests

1. **TOCTOU on ExecutionGate** — no test revokes consent between `decide()` and `operation()` execution and verifies the operation still runs (known window, see PERMISSION_GATE_SECURITY_AUDIT.md Finding MEDIUM-04)
2. **Permission decision durability** — no test verifies a permission decision survives process restart (it doesn't; in-memory only, Finding MEDIUM-03)
3. **SQLite busy contention** — no test with concurrent writers on `TaskStore` (no `busy_timeout` configured)
4. **Foreign key enforcement** — no test inserts a `task_journal` row with a non-existent `task_id` and checks enforcement (PRAGMA foreign_keys not enabled)
5. **Logger overflow / unbounded growth** — no test with high-volume logging
6. **Lock poisoning recovery** — `revocation_poison_fails_closed` covers revocation store; no test for `Logger` or `PermissionGateway` receipt mutex poisoning
7. **Expired consent in-flight** — no test where consent expires between decision and execution

## Test results

All adversarial tests pass: `cargo test --workspace` exit 0, 73 tests, 0 failures.

## Test-only findings

No production code defects were found by adversarial tests. All Stage 1B test bugs (3 cancellation.rs bugs) were fixed in the prior session. The adversarial suite confirms fail-closed behavior for revocation, receipt replay, and cancellation acknowledgment.

## Coverage recommendation (not implemented — audit only)

Add adversarial tests for:
- TOCTOU window: revoke between gate decision and operation, assert operation still executes (documents the known window)
- Permission decision durability: restart simulation, assert receipts are lost (documents Finding MEDIUM-03)
- SQLite busy contention: concurrent writers, assert behavior with default busy_timeout (0ms)
- Logger high-volume: assert no panic under concurrent log flood (unbounded growth documented)

These tests would document, not fix, the findings. Per audit authorization, production fixes require separate owner authorization.

## Verdict

**Adversarial testing: PASS.** All 19 adversarial/integration/smoke tests pass. Fail-closed behavior verified for revocation, receipt replay, and cancellation. Coverage gaps documented above (TOCTOU, durability, busy contention, foreign keys, logger overflow).
