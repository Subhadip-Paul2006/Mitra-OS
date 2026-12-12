# Architecture Alignment — Stage 1B

**Project:** Mitra OS
**Stage:** 1B
**Date:** 2026-12-11

## Alignment with AGENTS.md invariants

| Invariant | Stage 1B implementation | Status |
|---|---|---|
| Windows 10/11 x64, 4 GB RAM, no dedicated GPU | Target `x86_64-pc-windows-gnu`; CLI startup ~320–376 ms; binary ~3.8 MB; no background services | Validated (Loop I) |
| Offline: basic commands, notes, scheduling, reminders | CLI works offline; no network services | Partial (scheduling deferred) |
| Zero cost: no paid fallback or quota evasion | No paid APIs; no quota usage | Compliant |
| Event-driven execution, lazy initialization, bounded queues | `ExecutionGate` is on-demand; `CancellationToken` is lazy; `TaskStore` operations are bounded | Compliant |
| Concurrency, retries, memory | `BEGIN IMMEDIATE` serializes writers; CAS on `(version, generation)`; `SyntheticWorker` bounded by step count | Compliant |
| Sensitive data local by default | SQLite at `<data_directory>/mitra.db`; no secrets stored | Compliant |
| Non-LLM permission gate for consequential actions | `ExecutionGate` requires `Decision::Allowed` from `PermissionGateway` | Compliant |
| Global emergency cancellation and crash recovery | `CancellationToken` (request/confirm); `TaskStore::recover()` for crash recovery | Compliant |
| No mandatory Docker, WSL, Python, Node.js | Pure Rust + bundled SQLite; MinGW for C compilation only | Compliant |

## Alignment with Phase 02 runtime contracts

Stage 1B implements the durable persistence and crash recovery contracts deferred from Stage 1A:
- `TaskStore` with SQLite persistence (durable path)
- `TaskStore::recover()` for crash recovery
- `ExecutionGate` for permission enforcement at execution boundary
- Audit record persistence for decision auditability

## Boundaries

- **In scope**: task persistence, state transitions, cancellation, recovery, permission enforcement, audit persistence, synthetic worker
- **Out of scope**: scheduler, real command execution, filesystem ops, browser automation, connectors, AI inference, autonomous agents, medical assistance, network services, GUI, privileged process control, background services

## Cross-refs

[[PERSISTENCE_DESIGN]], [[IMPLEMENTATION_SUMMARY]], [[KNOWN_LIMITATIONS]]
