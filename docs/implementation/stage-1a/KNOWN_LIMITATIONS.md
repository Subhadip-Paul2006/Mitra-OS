# Stage 1A Known Limitations

**Project:** Mitra OS
**Stage:** 1A

## Limitations (by design)

1. **No durable scheduler.** Per spec §4, no durable scheduler is part of Stage 1A. Scheduling and missed-run policy are deferred to Stage 1B.
2. **No persistence.** `TaskTable`, `PermissionGateway` receipts, and `Logger` events are all in-memory. No SQLite storage (Phase 04 contract) and no crash recovery. State is lost on process exit.
3. **In-process permission gateway.** No process sandboxing or OS isolation (consistent with the 4 GB target constraint; deferred per ADR-0069).
4. **No secret vault.** No DPAPI or OS-backed secret storage. Stage 1A handles no secrets; credentials are out of scope.
5. **No Windows service / background daemon.** No background execution, no Task Scheduler registration, no tray integration.
6. **Synthetic CLI demos only.** `lifecycle-demo`, `permission-demo`, and `cancel-demo` are illustrations, not product features. No external tool execution, no AI inference, no Windows hardware control.
7. **No durability of cancellation across restarts.** `CancellationToken` is in-memory.
8. **ADRs remain PROPOSED.** No ADR is ratified or superseded by Stage 1A.

## Resource profile

- Zero dependencies; `std` only.
- No async runtime, no GUI framework, no browser engine, no model runtime, no GPU dependency.
- Memory footprint not yet measured (RESOURCE_BUDGETS.md budgets are UNBENCHMARKED).

## What must be true before Stage 1B

- `cargo clippy -D warnings` clean and `cargo test` green.
- Durable task persistence and audit-log persistence designed.
- Secret vault owner and DPAPI compatibility confirmed.
- Resource budgets measured on target hardware (Windows 10/11 x64, 4 GB RAM, no GPU).
