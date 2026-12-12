# Cross-Phase Consistency — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Method

Compared phase handovers, architecture documents, ADRs, the subsystem registry (`registry/subsystems.toml`), `docs/architecture/SUBSYSTEM_BOUNDARIES.md`, and security/requirements files for duplicate or contradictory components. For each shared responsibility the audit identifies whether exactly one authoritative subsystem exists. Severity reflects implementation risk if unresolved.

## Contradictions and duplicates

### CP-01 — Task lifecycle ownership (HIGH)

**Evidence:**
- `docs/architecture/runtime/TASK_LIFECYCLE.md` (Phase 02): 12-state machine (Created, Validating, AwaitingAuthorization, Queued, Running, Waiting, RetryScheduled, RecoveryRequired, Cancelling, Succeeded, Failed, TimedOut, Cancelled). Declared "the authoritative task transition contract." `Cancelling` subsumes "cancellation requested and acknowledged; it retains a phase field."
- `docs/architecture/automation/TASK_LIFECYCLE.md` (Phase 08): 16-state machine (CREATED, VALIDATING, AWAITING_APPROVAL, SCHEDULED, QUEUED, ADMITTED, RUNNING, PAUSING, PAUSED, RETRY_WAIT, COMPLETED, FAILED, CANCEL_REQUESTED, CANCELLED, EXPIRED, BLOCKED). States it "reuses Phase 02 task admission, lifecycle and attempts, and cancellation contracts" and that CREATED, QUEUED, RUNNING, COMPLETED, FAILED, CANCELLED "align with Phase 02."
- `docs/architecture/coding/CODING_SESSION_LIFECYCLE.md` (Phase 09): 15-session state machine.
- `docs/architecture/desktop/AUTOMATION_DASHBOARD.md` / `APPLICATION_LIFECYCLE.md` (Phase 12): additional task states and 11 application lifecycle states.

**Contradiction:** Two authoritative task lifecycle state machines coexist (Core vs Automate) with different state vocabularies (e.g. Phase 02 `Cancelling` subsumes requested+acknowledged; Phase 08 splits CANCEL_REQUESTED from CANCELLED; Phase 08 adds SCHEDULED/ADMITTED/PAUSED/EXPIRED/BLOCKED absent from Phase 02). Claimed alignment is not formally mapped. Ownership is split: registry assigns Core "task lifecycle and cancellation"; `SUBSYSTEM_BOUNDARIES.md` assigns Core "events, task state, cancellation, resource limits" and Tasks "schedule, triggers, workflows, notifications and recovery"; Phase 08 Durable Scheduler "hands admitted tasks to the Task Queue" while Phase 02 Core owns the bounded work queue.

**Recommendation:** Declare Core the single authoritative owner of task lifecycle and cancellation (per ADR-0018/0019/0020); Tasks owns durable scheduling, triggers and recurrence only; Phase 08 states not in Phase 02 must be mapped as automation-layer extensions, not a competing core machine; Phase 12 dashboard consumes both via IPC.

### CP-02 — Scheduler / background-execution ownership (HIGH)

**Evidence:**
- Phase 08 `DURABLE_SCHEDULER.md`: owns schedule computation, trigger times, missed-run handling, persistence; hands admitted tasks to Task Queue. Evaluates in-process scheduler, Windows Task Scheduler, Windows service, user-session background process, hybrid.
- Phase 10 `WINDOWS_BACKGROUND_LIFECYCLE.md`: evaluates user-session process, tray application, startup registration (HKCU), Windows service, Windows Task Scheduler, hybrid; recommends tray primary / Task Scheduler for scheduled tasks / service not recommended.
- Phase 12 `APPLICATION_LIFECYCLE.md` (11 states) and `SYSTEM_TRAY.md`: tray persistent, background process ownership, first launch/startup/background startup/shutdown.
- Phase 02 Core: owns resource admission and bounded work queue.

**Contradiction:** Three overlapping owners (Phase 08 scheduler, Phase 10 Windows background lifecycle, Phase 12 application lifecycle/tray) for background execution, startup, sleep/resume and missed-run policy. No single authoritative subsystem; Windows service vs Task Scheduler vs in-process recommendations differ across docs without reconciliation.

**Recommendation:** Core owns resource admission and the bounded work queue; Tasks/Durable Scheduler owns schedule computation and trigger emission; System owns Windows-specific execution models (startup, Task Scheduler, service evaluation, power events); Desktop owns tray and application lifecycle UI. One document (recommended: Phase 10 `BACKGROUND_LIFECYCLE.md`) must be the canonical Windows background-execution reference, with others cross-referencing it.

### CP-03 — Permission gateway ownership unassigned (HIGH)

**Evidence:**
- `docs/security/PERMISSION_MODEL.md`: deterministic gate checks actor, capability, target, expiry, receipt; LLM cannot approve itself; unknown policy denies.
- `docs/decisions/ADR-0027.md`: independent deterministic gate at the effect boundary.
- `docs/architecture/runtime/RUNTIME_SECURITY.md`: gate behavior by action class.
- Phase 06 `ADR-0074.md` (permission model) and `CONNECTOR_SECURITY.md`: permission gateway mediates every MCP invocation.
- Phase 12 `PRIVACY_PERMISSION_CENTER.md`: centralized permission request/approval/audit UI.
- `docs/architecture/SUBSYSTEM_BOUNDARIES.md` boundary table: Core "must not own: Model policy or OS privileges"; Brain "must not own: Permission approval." No row assigns permission approval to any subsystem.

**Contradiction:** The permission gate is described as independent and authoritative, but no subsystem in the boundary table owns it. Core is explicitly barred from OS privileges; Brain is barred from permission approval; Connect is barred from global authorization policy. The owner is undefined.

**Recommendation:** Assign the independent permission gate as a Core-owned runtime service (per ADR-0027), with the Phase 12 Privacy Permission Center as its consent UI surface only. Amend `SUBSYSTEM_BOUNDARIES.md` to name the owner.

### CP-04 — Credential management duplicated across four documents (MEDIUM)

**Evidence:**
- Phase 03 `CREDENTIAL_MANAGEMENT.md`: credential lifecycle, DPAPI candidate storage, opaque references.
- Phase 06 `OAUTH_AND_CREDENTIALS.md`: auth code + PKCE, refresh, revocation, account isolation, secure storage evaluation.
- Phase 12 `CONNECTOR_MANAGEMENT.md`: connected accounts, permissions, token expiration, revocation; "no raw credentials displayed/logged."
- `docs/security/SECRET_MANAGEMENT.md`: DPAPI or equivalent OS-backed storage under user identity.

**Contradiction:** Credential lifecycle, storage (DPAPI), OAuth flow, revocation and token handling are each specified in 2–4 documents with no declared single source of truth. Risk of inconsistent revocation propagation (Phase 06 says revocation clears tokens and cache; Phase 12 connector revocation scope unstated relative to Phase 06).

**Recommendation:** Connect owns OAuth lifecycle and per-connector credentials; Core owns the credential store abstraction and secret storage policy (DPAPI candidate); Desktop UI surfaces (Phase 12 Connector Management) are consumers only. Document revocation propagation in one place (recommended: Phase 06 `OAUTH_AND_CREDENTIALS.md`).

### CP-05 — Memory ownership fuzzy (MEDIUM)

**Evidence:**
- `SUBSYSTEM_BOUNDARIES.md`: Brain owns "providers, routing, quota, context and memory."
- Phase 04 memory docs: taxonomy, SQLite storage, 16 schemas, admission pipeline, retrieval, RAG, consolidation, restricted medical domain.
- Phase 11 `HEALTH_MEMORY.md`: health memory separated from general memory, provenance labeling.
- Phase 12 `MEMORY_EXPLORER.md`: searchable memory with provenance, correction, deletion, retention; health memory isolated, not exposed through general search.

**Contradiction:** Memory is assigned to Brain in the boundary table but specified in Phase 04 docs outside the intelligence directory; Phase 11 adds a restricted health memory domain; Phase 12 adds a Memory Explorer UI. The admission-pipeline gate (Phase 04) and health isolation (Phase 11) could conflict if implemented independently.

**Recommendation:** Core owns durable storage (SQLite) per ADR-0043; Brain owns memory policy, retrieval, admission pipeline and consolidation; Health owns the restricted medical memory domain with separate encryption; Desktop Memory Explorer is a UI consumer. Health memory isolation must be enforced at the Core storage layer, not only at the UI layer.

### CP-06 — Event routing ownership ambiguous (MEDIUM)

**Evidence:**
- Phase 02 `EVENT_BUS.md`: Core event bus, typed event routing (ADR-0017).
- Phase 10 `SYSTEM_EVENTS.md`: event contracts for app launch, file changes, device events, power events, session events.
- `SUBSYSTEM_BOUNDARIES.md`: Core owns events; System owns Windows operations after authorization.

**Contradiction:** Windows-sourced system events are specified in Phase 10 (System) but routed on Core's event bus (Phase 02). Ownership of event ingestion vs routing is unstated; phase boundary between System adapter and Core bus could duplicate event handling.

**Recommendation:** Core owns the event bus and routing; System owns Windows event capture and translation into Core-typed events. One contract (Phase 02 `EVENT_BUS.md`) must be canonical.

### CP-07 — Notifications split UI/backend with unstated ownership (MEDIUM)

**Evidence:**
- Phase 08 `NOTIFICATION_SYSTEM.md`: Mitra Notify, channels, quiet hours, privacy.
- Phase 12 `NOTIFICATION_CENTER.md`: task completion, approval requests, errors, security alerts; lock-screen protection.

**Contradiction:** Plausible UI/backend split, but ownership (Tasks vs Core vs Desktop) and delivery contract between Notification System and Notification Center are not defined.

**Recommendation:** Tasks owns the durable notification lifecycle; Desktop Notification Center is the UI consumer; Phase 08 document is canonical for backend behavior.

### CP-08 — Cancellation semantics duplicated (MEDIUM)

**Evidence:**
- Phase 02 `CANCELLATION.md`: monotonic cancellation, global emergency signal rejects new effectful work, stops eligible jobs.
- Phase 05 `BARGE_IN_AND_CANCELLATION.md`: interruption phrases, emergency stop, cancellation propagation.
- Phase 08 `ADR-0107.md`: emergency stop.
- Phase 12 `AUTOMATION_DASHBOARD.md`: task cancellation semantics (cancellation requested vs confirmed cancellation).

**Contradiction:** Four documents define cancellation/emergency-stop behavior with no unified contract. Risk that voice barge-in, automation cancellation and global emergency stop behave inconsistently.

**Recommendation:** Core `CANCELLATION.md` is canonical; voice and automation are consumers that propagate the same cancellation token; emergency stop is a Core-level global signal, not per-subsystem.

### CP-09 — Recovery contracts duplicated (MEDIUM)

**Evidence:**
- Phase 02 `PERSISTENCE_AND_RECOVERY.md`: durable recovery, interrupted task reconciliation.
- Phase 08 `PERSISTENCE_AND_RECOVERY.md`: SQLite checkpoints, recovery manager.
- Phase 12 `CRASH_DIAGNOSTICS.md` + `BACKUP_RESTORE_UNINSTALL.md`: crash detection, diagnostic bundles, restore verification.

**Contradiction:** Two persistence/recovery documents plus crash diagnostics and backup/restore scopes overlap without a single recovery owner.

**Recommendation:** Core owns durable recovery and crash reconciliation; Desktop owns crash diagnostics UI and user-facing restore choices; backup/restore data-retention choices are Desktop settings over Core storage contracts.

### CP-10 — Resource profiles inconsistent across eight documents (MEDIUM)

**Evidence:**
- Phase 02 `RESOURCE_MANAGEMENT.md`, Phase 04 `RESOURCE_MANAGEMENT.md`, Phase 05 `RESOURCE_MANAGEMENT.md`, Phase 06 `RESOURCE_MANAGEMENT.md`, Phase 08 `RESOURCE_MANAGEMENT.md`, Phase 10 `RESOURCE_MANAGEMENT.md`, Phase 12 `PERFORMANCE_PROFILES.md`: each defines Ultra Lite (4 GB) / Balanced (8 GB) / Performance (16 GB+) profiles with different component scope.
- `docs/performance/RESOURCE_BUDGETS.md`: core 30–60 MB, Ultra Lite idle under 100 MB, active under 500 MB — unmeasured.
- All budgets UNBENCHMARKED everywhere.

**Contradiction:** No single source of truth for per-component RAM/CPU/disk budgets; profiles cannot be compared across phases; no budget is measured, so no phase can claim 4 GB compatibility.

**Recommendation:** One canonical resource budget document (recommended: `docs/performance/RESOURCE_BUDGETS.md` owned by Core) with per-component caps; all phase resource docs cross-reference it; mark all budgets UNBENCHMARKED until 4 GB target-device measurement.

### CP-11 — Graphify status reporting inconsistent (LOW)

**Evidence:**
- Phase 04 handover: Graphify refresh "pending."
- Phase 07 handover: Graphify refresh "pending."
- Phase 08 handover: refresh complete, 3145 nodes / 3807 edges / 338 communities.
- Phase 09 audit: refresh complete, 3545 nodes / 4266 edges / 382 communities.
- Phases 10–12 handovers: Graphify refresh BLOCKED; existing graph reflects commit `d23fc43f`.
- `graphify-out/GRAPH_REPORT.md`: graph built from commit `d23fc43f` (= current HEAD); 3545 nodes / 4266 edges / 382 communities.

**Contradiction:** Handovers disagree on whether refresh ran and its result. Current `GRAPH_REPORT.md` matches Phase 09 audit numbers but the report lists only a subset of hubs; inclusion of Phase 10–12 documentation (untracked files) is unverified.

**Recommendation:** Treat Graphify refresh as BLOCKED until `graphify` CLI is invocable; after unblocking, verify phase-10/11/12 doc nodes are present.

### CP-12 — Startup / tray / background startup triplication (LOW)

**Evidence:**
- Phase 10 `WINDOWS_BACKGROUND_LIFECYCLE.md`: startup registration via Startup folder / Run registry key (HKCU), explicit user installation, uninstall removes entries.
- Phase 08 `WINDOWS_BACKGROUND_EXECUTION.md`: Windows lifecycle evaluation, sleep/resume/restart.
- Phase 12 `APPLICATION_LIFECYCLE.md`: first launch, normal startup, background startup, tray-only mode; `SYSTEM_TRAY.md`: background process ownership.

**Contradiction:** Startup registration and background startup are specified in three phases with no single owner or cross-reference.

**Recommendation:** Phase 10 `BACKGROUND_LIFECYCLE.md` is canonical for Windows registration mechanics; Phase 12 application lifecycle consumes it for UI behavior.

## Summary

- HIGH: CP-01, CP-02, CP-03
- MEDIUM: CP-04, CP-05, CP-06, CP-07, CP-08, CP-09, CP-10
- LOW: CP-11, CP-12

No contradiction blocks documentation completeness; all must be resolved before implementation because each affects the single-owner rule required by the Phase 13 cross-phase architecture review.
