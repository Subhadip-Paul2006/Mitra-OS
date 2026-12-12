# Subsystem Ownership Matrix — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Purpose

Establish exactly one authoritative subsystem per shared responsibility, resolving the duplicates and contradictions identified in `CROSS_PHASE_CONSISTENCY.md`. This matrix is the canonical reference for implementation assignments. "Owner" = the subsystem that defines the contract, holds the state, and is the single point of truth. "Consumer" = subsystems that use the contract via IPC or well-defined interfaces. All entries are proposed and unimplemented.

## Matrix

| # | Responsibility | Authoritative owner | Consumers | Evidence / source docs | Open decision |
|---|---|---|---|---|---|
| SO-01 | Task lifecycle & cancellation state machine | Core | Tasks, Automation (dashboard), Voice (barge-in), Desktop | `docs/architecture/runtime/TASK_LIFECYCLE.md` (Phase 02, declared authoritative); ADR-0018/0019/0020 | Formal mapping of Phase 08 extra states (SCHEDULED/ADMITTED/PAUSED/EXPIRED/BLOCKED) as automation-layer extensions |
| SO-02 | Durable scheduling, trigger computation, recurrence, missed-run handling | Tasks (Durable Scheduler) | Core (admission/work queue), Automation | `docs/architecture/automation/DURABLE_SCHEDULER.md` (Phase 08) | None beyond CP-02 reconciliation |
| SO-03 | Model gateway, routing, fallback, quota, provider policy | Brain | Health (model routing reuses gateway), Voice (STT/TTS providers), Research | `docs/architecture/intelligence/INTELLIGENCE_GATEWAY.md` (Phase 03); `docs/architecture/health/HEALTH_MODEL_ROUTING.md` (Phase 11 reuses Phase 03) | Provider selection unverified; gateway is illustrative traits only |
| SO-04 | Independent permission gate decision (fail-closed, receipt-based, model cannot self-authorize) | Core (independent gate per ADR-0027) | All subsystems; Desktop Privacy Permission Center = consent UI only | `docs/security/PERMISSION_MODEL.md`; `docs/decisions/ADR-0027.md`; `SUBSYSTEM_BOUNDARIES.md` currently assigns NO owner | Assign owner in `SUBSYSTEM_BOUNDARIES.md`; clarify Core may own policy decision despite "must not own OS privileges" |
| SO-05 | Credential store abstraction + secret storage policy (DPAPI candidate under user identity) | Core | Connect (OAuth lifecycle), Desktop (Connector Management UI) | `docs/security/SECRET_MANAGEMENT.md`; Phase 03 `CREDENTIAL_MANAGEMENT.md` | DPAPI vs equivalent not selected; revocation propagation undocumented |
| SO-06 | OAuth lifecycle (auth code + PKCE, refresh, revocation, account isolation) | Connect | Core (store abstraction), Desktop UI | Phase 06 `OAUTH_AND_CREDENTIALS.md`; Phase 12 `CONNECTOR_MANAGEMENT.md` | No provider selected; token expiration handling split across docs |
| SO-07 | Durable storage (SQLite), schemas, migrations, backup/restore contracts | Core | Brain (memory), Health (vault), Tasks (checkpoints), Desktop (restore UI) | Phase 04 memory docs; `docs/security/DATA_PRIVACY.md` | Migration strategy unverified; encryption-at-rest not selected |
| SO-08 | Memory policy, admission pipeline, retrieval, RAG, consolidation | Brain | Health (restricted domain), Desktop (Memory Explorer UI) | Phase 04 memory taxonomy; `HEALTH_MEMORY.md` (Phase 11); `MEMORY_EXPLORER.md` (Phase 12) | Boundary between Brain memory and Health memory domain unstated at storage layer |
| SO-09 | Restricted health memory domain (separate encryption, provenance, excluded from general search) | Health | Brain (cross-references only), Desktop (not exposed via general search) | `HEALTH_MEMORY.md`; `MEDICAL_SAFETY.md` | Storage-layer enforcement vs UI-only enforcement unresolved |
| SO-10 | Event bus, typed event routing | Core | System (Windows event capture), Voice, Automation, Desktop | `docs/architecture/runtime/EVENT_BUS.md` (Phase 02); `docs/architecture/desktop/SYSTEM_EVENTS.md` (Phase 10) | Windows event ingestion vs Core routing split unstated |
| SO-11 | Windows-specific execution models: startup (HKCU Run/Startup folder), Windows Task Scheduler, service evaluation, tray persistence, sleep/resume | System | Core (resource admission), Desktop (tray UI, application lifecycle) | `docs/architecture/windows/BACKGROUND_LIFECYCLE.md` (Phase 10 recommended canonical); Phase 08 `WINDOWS_BACKGROUND_EXECUTION.md`; Phase 12 `APPLICATION_LIFECYCLE.md` / `SYSTEM_TRAY.md` | Tray-primary vs hybrid recommendation not reconciled across docs |
| SO-12 | Notifications durable lifecycle (channels, quiet hours, privacy) | Tasks | Desktop (Notification Center UI), Automation (approval requests) | Phase 08 `NOTIFICATION_SYSTEM.md`; Phase 12 `NOTIFICATION_CENTER.md` | Delivery contract between backend and UI undefined |
| SO-13 | Background process & application lifecycle UI (tray, first launch, startup, background startup, shutdown) | Desktop | System (registration mechanics), Core (admission) | Phase 12 `APPLICATION_LIFECYCLE.md`; `SYSTEM_TRAY.md` | Overlaps SO-11; Phase 10 must be canonical for registration |
| SO-14 | Recovery & crash reconciliation (durable recovery, interrupted task reconciliation, checkpoints) | Core | Tasks, Desktop (crash diagnostics UI) | Phase 02 `PERSISTENCE_AND_RECOVERY.md`; Phase 08 `PERSISTENCE_AND_RECOVERY.md`; Phase 12 `CRASH_DIAGNOSTICS.md` | Two recovery docs must be merged into one contract |
| SO-15 | Crash diagnostics & user-facing restore choices | Desktop | Core (recovery contracts) | Phase 12 `CRASH_DIAGNOSTICS.md`; `BACKUP_RESTORE_UNINSTALL.md` | Diagnostic bundle contents unverified |
| SO-16 | Resource budgets: Ultra Lite / Balanced / Performance per-component caps (RAM/CPU/disk) | Core (one canonical doc) | All subsystems | `docs/performance/RESOURCE_BUDGETS.md`; phase-level `RESOURCE_MANAGEMENT.md` docs (8 copies, inconsistent) | All budgets UNBENCHMARKED; 4 GB compatibility claim unverified |
| SO-17 | Connectors & MCP invocation, permission-gated | Connect | Core (gate), Research (browser adapter) | Phase 06 connector guidances (9); `CONNECTOR_SECURITY.md` | No connector provider selected |
| SO-18 | Browser/proxy/research adapter, provenance, citations | Research | Core (events), Desktop (research UI) | Phase 07 research docs (29); Obscura identity unresolved | Browser adapter is provider-neutral fallback; Obscura project identity ambiguous |
| SO-19 | Voice pipeline: capture, wake-word, VAD, STT, TTS, multilingual EN/HI/BN | Voice | Brain (utterance handling), Desktop (voice UI) | Phase 05 voice docs (24); 20 scenarios | No engine selected; Windows audio APIs unverified; all claims UNVERIFIED |
| SO-20 | Automation dashboard & scheduled task management UI | Desktop Automation | Tasks (scheduler), Core (cancellation) | Phase 12 `AUTOMATION_DASHBOARD.md` | Cancellation semantics (requested vs confirmed) must use Core contract |
| SO-21 | Coding workspace isolation, diff review, checkpoints, command execution | Code (Phase 09) | Core (permission gate for file writes), Desktop (CLI/IDE surface) | Phase 09 coding docs (30) | No prototype; human-approval-before-write unverified |
| SO-22 | Health clinical engine: triage, symptom information, emergency handling, crisis resources | Health | Voice (medical utterances), Desktop (health UI) | Phase 11 health docs (24); `MEDICAL_SAFETY.md` | NO-GO for health implementation until independent clinical, legal, security review |
| SO-23 | Identity / Obscura research adapter | Research | Connect (account linking), Desktop | Phase 07 docs; ADR-0080–0094 | Obscura project identity unresolved (5+ projects share the name) |
| SO-24 | Windows API surface: process, filesystem, UI Automation, audio, power, hardware | System | Core, Voice, Desktop | Phase 10 system integration docs (25) | All Windows API usage unverified on target hardware |
| SO-25 | Settings & onboarding flows | Desktop | Core (storage contracts), Identity | Phase 12 `SETTINGS.md`, `ONBOARDING.md`, `IDENTITY_PANEL.md` | Settings schema unverified |
| SO-26 | Logging & audit trail | Core | All subsystems (via contract) | `docs/security/` policy files; Phase 12 `APP_SETTINGS.md` implied | No log format, retention or redaction contract documented |
| SO-27 | Installer, update flow, code signing, rollback | Desktop | Core (verification contracts), System (registration) | Phase 12 `INSTALLER.md`, `UPDATES.md` | No installer built or signed; update signing unverified |

## Boundary-table corrections required

`docs/architecture/SUBSYSTEM_BOUNDARIES.md` currently:
- Assigns "task lifecycle and cancellation" to Core (consistent with SO-01).
- Assigns "permission approval" to NO subsystem (contradicts SO-04 — Core should own the independent gate decision).
- Bars Core from "OS privileges" and Brain from "permission approval" without naming an alternative owner (CP-03).

Recommended amendment: add an explicit row "Permission gate (decision) — Core; consent UI — Desktop" and update Core's "must not own" to "must not own OS elevation/privilege escalation; owns policy decision at the effect boundary."

## Status

All ownership assignments are PROPOSED. None is implemented, tested, or benchmarked. This matrix must be approved by the owner before any implementation begins.
