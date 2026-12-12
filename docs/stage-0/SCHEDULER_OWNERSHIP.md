# Scheduler and Background-Execution Ownership Reconciliation — Loop C

**Status: Stage 0 finding — proposed reconciliation, documentation only.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, Windows service, scheduled task, or runtime behavior is changed by this document. All components are UNIMPLEMENTED contracts.

## Purpose

Reconcile scheduler and background-execution ownership across Phase 08 (Mitra Automate Durable Scheduler), Phase 10 (Mitra System Windows background execution), and Phase 12 (Mitra Desktop application lifecycle) so that Stage 1 has one unambiguous owner for each piece of scheduled work. This addresses contradiction CP-02 (scheduler/background-execution ownership split across Phases 08/10/12) from the Phase 13 audit.

## Source specifications reviewed

| Document | Phase | Subsystem | Claim |
|---|---|---|---|
| docs/architecture/automation/DURABLE_SCHEDULER.md | 08 | Mitra Automate (Durable Scheduler boundary: Mitra Core) | Durable Scheduler owns schedule computation, trigger time determination, missed-run handling, and schedule persistence; hands admitted tasks to the Task Queue; does not execute tasks |
| docs/architecture/automation/WINDOWS_BACKGROUND_EXECUTION.md | 08 | Mitra Automate / System | Hybrid recommendation: Task Scheduler wakes the worker; tray/user-session process executes; nothing runs while powered off |
| docs/architecture/desktop/APPLICATION_LIFECYCLE.md | 12 | Mitra Desktop | Background process owns tray icon, notifications, and scheduled task coordination; scheduled tasks owned by the application process, not a system service; no Windows service, no startup task registered by the application |
| docs/architecture/desktop/DESKTOP_ARCHITECTURE.md | 12 | Mitra Desktop | Desktop shell consumes the scheduler via local IPC; does not duplicate the scheduler |
| ADR-0095 | 08 | Automate | Hybrid durable scheduler: SQLite-persisted schedules reconciled on restart; missed-run policy configurable per task (skip, run once on resume, require user confirmation) |
| ADR-0103 | 10 | Automate | Hybrid architecture: Windows Task Scheduler wakes the worker; tray/user-session process executes; nothing runs while powered off; notifications, tray, voice, approvals require an active user session |
| ADR-0118 | 10 | Mitra System | Background execution models: user-session process, tray application, startup registration, Task Scheduler, hybrid; Task Scheduler used for scheduled background tasks, not continuous execution; no Windows services by default |

Supporting: docs/architecture/automation/AUTOMATION_ARCHITECTURE.md (Durable Scheduler listed under Mitra Core boundary), docs/architecture/runtime/TASK_LIFECYCLE.md (Queued → Running via lease acquired).

## Contradiction CP-02: what conflicts

1. **Three claimants for scheduled tasks.** ADR-0095/AUTOMATION_ARCHITECTURE place the Durable Scheduler inside **Mitra Core**. Phase 12 APPLICATION_LIFECYCLE.md says scheduled tasks are owned by the **application process** (desktop shell), not a system service. ADR-0118 places Task Scheduler integration inside **Mitra System**. No document names a single owner for the end-to-end path from schedule definition to wake to execution.

2. **Registration ambiguity.** Phase 12 says the application registers no Windows service and no startup task; ADR-0103 says Windows Task Scheduler wakes the worker. It is unspecified who creates the Task Scheduler registration (application installer? desktop shell at first launch? System component?) and under what user context.

3. **Wake/reconcile split.** The Durable Scheduler (Core) reconciles missed schedules on restart; the desktop background process (Phase 12) coordinates scheduled tasks; System (ADR-0118) emits session lifecycle events (login, logout, sleep, resume). The hand-off points between them are undefined.

4. **Session-boundary assumptions diverge.** ADR-0103 and WINDOWS_BACKGROUND_EXECUTION.md state clearly that no option executes while powered off and interactive approvals need an active user session, but no owner is assigned for enforcing that contract at wake time.

## Reconciliation decision

**Durable Scheduler owns schedule logic and persistence; the desktop application process owns Windows registration and wake coordination; Mitra System owns OS session event delivery.** This matches ADR-0095 (Durable Scheduler computes and persists schedules, hands admitted tasks to the Task Queue), ADR-0118 (Task Scheduler for scheduled background tasks only; no Windows services by default), and Phase 12 (application process owns scheduled task coordination; no service or startup task registered by the app).

### Ownership matrix

| Concern | Owner | Mechanism | Boundary |
|---|---|---|---|
| Schedule computation, recurrence series, missed-run policy, schedule persistence | Durable Scheduler | SQLite-persisted schedule; computes single run time or recurrence series | Mitra Core (Automation boundary) |
| Schedule → Task Queue hand-off at trigger time | Durable Scheduler | Emits admitted task to Task Queue | Mitra Core |
| Task Queue, admission, execution, cancellation | Task Queue / Resource Admission Controller / Execution Coordinator | Queued → Admitted → Running via attempt lease | Mitra Core |
| Windows Task Scheduler registration (wake trigger) | Desktop application process | Application registers its scheduled task at first launch/startup; no service, no separate startup task | Mitra Desktop (Phase 12) |
| Windows session events: login, logout, lock, sleep, resume, restart | Mitra System | OS session adapter delivers events to Core and desktop | Mitra System (Phase 10) |
| Wake after sleep/resume; reconcile missed runs | Durable Scheduler (woken by desktop process) | Scheduler reconciles durable state; missed-run policy applied per instance | Mitra Core |
| Interactive approvals, tray, notifications, voice at wake | Desktop application process | Requires active user session; deferred if no session | Mitra Desktop |
| No execution while powered off | All owners | Documented constraint, enforced by scheduler and wake logic | Cross-boundary invariant |

### Reconciled wake flow

1. System resume or user login: Mitra System delivers the session event to the desktop background process and Core.
2. Desktop background process ensures its Task Scheduler registration exists (registered once at first launch; re-verified on startup).
3. Durable Scheduler (Core) reconciles durable schedule state against the clock, applies the per-task missed-run policy (skip / run once on resume / require user confirmation), and emits due tasks to the Task Queue.
4. Task Queue → Resource Admission Controller → Execution Coordinator runs the task through the Phase 02 task lifecycle; interactive steps require an active user session, else they wait.

### Invariant preserved

No Windows service is installed by default (ADR-0118, Phase 12); no startup task is registered by the application (Phase 12); scheduled work is driven by the Durable Scheduler plus a single Task Scheduler registration owned by the desktop application process. Nothing executes while the device is powered off; a sleeping computer cannot run local tasks.

## Unresolved after reconciliation (open decisions, Stage 1)

- Who creates the Task Scheduler registration: installer at install time, or desktop shell at first launch? (Phase 12 INSTALLATION_PACKAGING.md vs APPLICATION_LIFECYCLE.md do not say.)
- Exact registration trigger (daily time trigger vs event trigger on session unlock) and whether it survives Windows updates.
- Whether the Durable Scheduler runs in-process in the desktop background process or as a separate Core worker; ADR-0095 lists in-process vs hybrid as an open alternative.
- Persistence schema for schedules (SQLite, Phase 04; unimplemented).
- Clock-change and DST handling edge cases (nonexistent/ambiguous local times) need explicit policy per schedule.

## Verification status

UNVERIFIED — documentation only. No scheduler, Task Scheduler registration, or background worker exists. No behavior can be tested until implementation authorization.

## Cross-references

- docs/architecture/automation/DURABLE_SCHEDULER.md — Durable Scheduler contract
- docs/architecture/automation/WINDOWS_BACKGROUND_EXECUTION.md — Windows lifecycle events
- docs/architecture/desktop/APPLICATION_LIFECYCLE.md — Phase 12 background service ownership
- docs/architecture/desktop/DESKTOP_ARCHITECTURE.md — desktop trust boundary and IPC
- docs/architecture/runtime/TASK_LIFECYCLE.md — Phase 02 task lifecycle (Queued → Running via lease)
- ADR-0095 / ADR-0103 / ADR-0118
- docs/security/PERMISSION_MODEL.md — consequential actions still require the permission gateway (Loop D)
