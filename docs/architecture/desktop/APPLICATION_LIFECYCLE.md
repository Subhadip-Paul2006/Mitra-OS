# Application Lifecycle — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, service registration, startup task, or lifecycle implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed application lifecycle for the Mitra OS desktop application: first launch, normal startup, background startup, window close, tray-only mode, shutdown, crash, recovery, restart, Windows logout, Windows sleep, Windows resume. Integrates with Phase 02 and Phase 10. Defines ownership of background services and scheduled tasks.

## Lifecycle states

| State | Description |
|-------|-------------|
| First launch | Onboarding runs; no permissions granted silently |
| Normal startup | Main window opens; user session active |
| Background startup | Tray icon and background process start; no main window |
| Window close | Main window closed; background process continues |
| Tray-only mode | No main window; tray and notifications active |
| Shutdown | Background process stopped; tray icon removed |
| Crash | Process terminated unexpectedly; crash diagnostics offered |
| Recovery | Application restores state after crash; user prompted |
| Restart | Application restarts; settings and data preserved |
| Windows logout | Application notified; session locked |
| Windows sleep | Application notified; background activity pauses |
| Windows resume | Application notified; background activity resumes |

## Background service ownership

- The background process owns tray icon, notifications, and scheduled task coordination.
- No Windows service is registered; no startup task is registered by the application.
- Background activity is observable via tray and notification center.
- Scheduled tasks are owned by the application process, not a system service.

## Windows integration

- Windows logout: session locked; sensitive data not exposed.
- Windows sleep: background activity pauses; network-dependent features defer.
- Windows resume: background activity resumes; pending notifications delivered.

## Crash and recovery

- Crash detected on next launch; crash diagnostics UI offered (see CRASH_DIAGNOSTICS.md).
- Recovery restores last-known-safe state; user prompted before resuming.
- Crash reports exclude secrets (see CRASH_DIAGNOSTICS.md).

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [System Tray](SYSTEM_TRAY.md)
- [Settings](SETTINGS.md)
- [Crash Diagnostics](CRASH_DIAGNOSTICS.md)
- [Phase 02 Core Runtime](../runtime/INDEX.md) — lifecycle baseline (reference only)
- [Phase 10 Windows Security Model](../../security/PERMISSION_MODEL.md) — UAC/ACL (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
