# Corrected Stage 1B Gates

This document corrects the previous Stage 1A.5 report's gate structure. Entry gates are pre-conditions that must hold **before** Stage 1B implementation begins. Exit gates are capabilities Stage 1B is expected to deliver. Deferred scope is explicitly excluded from Stage 1B.

## Stage 1B Entry Gates (must hold before implementation begins)

| # | Gate | Criterion | Evidence | Status |
|---|------|-----------|----------|--------|
| E-01 | Independent review completed | A genuinely independent review session has inspected source and produced findings | This document (REVIEWER_INDEPENDENCE.md: VERIFIED) | PASS |
| E-02 | No unresolved CRITICAL/HIGH defects | Zero CRITICAL/HIGH findings in current Stage 1A foundation | SECURITY_FINDINGS_REGISTER.md: 0 CRITICAL, 0 HIGH | PASS |
| E-03 | Canonical architecture contracts established | Task lifecycle, permission gateway, cancellation contracts are documented and code-verified | TASK_LIFECYCLE_RECONCILIATION.md, PERMISSION_GATEWAY_OWNERSHIP.md (Stage 0); source audit (this review) | PASS |
| E-04 | Working-tree baseline preserved | No commits, pushes, or resets; working tree intact | git status: modified + untracked, nothing committed | PASS |
| E-05 | Stage 1B scope approved | Owner has explicitly authorized Stage 1B scope | NOT GRANTED — owner authorization pending | PENDING |
| E-06 | Existing Rust validation passing | `cargo fmt`, `cargo check`, `cargo clippy -D warnings`, `cargo test` all PASS | VALIDATION_EVIDENCE.md | PASS |

Entry gate E-05 (owner authorization) is pending — Stage 1B authorization is NOT GRANTED.

## Stage 1B Exit Gates (capabilities Stage 1B must deliver)

| # | Gate | Capability | Verification |
|---|------|------------|--------------|
| X-01 | Durable task persistence | Task state survives process restart; crash recovery for task table | Test: task state survives simulated restart |
| X-02 | Crash recovery | System recovers to consistent state after crash; no lost tasks | Test: consistent state after simulated crash |
| X-03 | Enforced authorization at controlled boundary | `PermissionGateway::decide()` called automatically before task admission, lifecycle transitions, and consequential actions | Test: unauthorized state transition blocked by gateway |
| X-04 | Enforced cancellation | Running task transitions to Cancelling/Cancelled within bounded time when token requested | Test: bounded cancellation response time |
| X-05 | Durable redacted audit records | Permission decisions persisted to durable, redacted audit log | Test: audit records survive restart; secrets redacted |
| X-06 | Scheduler enforcing concurrency | `max_concurrent_tasks` bound enforced; tasks beyond limit wait in Queued | Test: scheduler admits up to bound, queues excess |

## Deferred Scope (explicitly NOT Stage 1B)

The following are explicitly out of scope for Stage 1B and should not be required as entry or exit gates:

- **Full scheduling**: Complex scheduling algorithms, cron, recurring tasks, missed-run policies
- **Complex automation**: Multi-step workflows, conditional branching, complex dependencies
- **Medical assistance**: Health-related features, health data handling, medical decision support
- **Unrestricted command execution**: Arbitrary shell command execution, unrestricted process spawning
- **Advanced agent orchestration**: Multi-agent coordination, distributed task execution, agent-to-agent communication
- **Persistent secret vault**: DPAPI/OS-backed secret storage (deferred beyond Stage 1B per Stage 0)
- **Full persistence**: SQLite, file-based durability beyond task state and audit log

## Gate Relationships (corrected)

The previous report incorrectly listed R-02 (crash recovery), R-03 (scheduler), R-04 (enforced cancellation), and R-05 (automatic permission enforcement) as **entry** gates. These are **exit** gates — they are capabilities Stage 1B must implement, not pre-conditions for starting it. Requiring them as entry gates would be circular: Stage 1B cannot implement crash recovery before it begins.

**Correct separation:**
- **Entry gates (E-01 to E-06)**: Pre-conditions verified by this review. E-01 through E-04 and E-06 are PASS. E-05 (owner authorization) is PENDING.
- **Exit gates (X-01 to X-06)**: Stage 1B deliverables, not yet implemented.
- **Deferred scope**: Explicitly excluded from Stage 1B.

## Stage 1B Recommendation

**CONDITIONAL GO** — Stage 1B may begin once owner authorization (E-05) is granted. All other entry gates are satisfied. Stage 1B must deliver exit gates X-01 through X-06 before progressing further.