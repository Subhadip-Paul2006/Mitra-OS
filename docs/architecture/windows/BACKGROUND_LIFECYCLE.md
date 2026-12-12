# Windows Background Lifecycle

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows background execution implementation is introduced by this document.

## Purpose

Design Windows background lifecycle for Mitra System on Windows, integrating with Phase 08 automation. Evaluate user-session process, tray application, startup registration, Windows service, Windows Task Scheduler, and hybrid lifecycle. Define behavior during login, logout, lock, unlock, sleep, hibernate, resume, restart, shutdown, and user switching.

Document actual Windows constraints. Do not promise execution while the machine is powered off.

## Lifecycle models evaluated

| Model | Description | Constraints | Recommended |
|-------|-------------|-------------|-------------|
| User-session process | Runs in user session; stops on logout | No execution after logout | Yes (primary) |
| Tray application | Visible tray icon; user session only | No execution when closed | Yes (secondary) |
| Startup registration | Auto-start at login via registry/Startup folder | User login required | Yes (for tray app) |
| Windows service | Session 0; runs without user login | Complex; admin install; not recommended | No |
| Windows Task Scheduler | Scheduled tasks; trigger-based | Task Scheduler service required | Yes (for scheduled tasks) |
| Hybrid lifecycle | Tray app + Task Scheduler for background work | Most flexible | Yes (future) |

## Behavior during Windows session events

| Event | Behavior |
|-------|----------|
| Login | Tray app starts; session initialized; capabilities verified |
| Logout | Session terminated; background activity paused; state checkpointed |
| Lock | Operations paused; sensitive data protected; resume on unlock |
| Unlock | Session resumed; capabilities re-verified; paused ops resume if authorized |
| Sleep | Background activity paused; session state preserved |
| Hibernate | Session checkpointed; execution stops; restore on resume |
| Resume | Capabilities re-verified; paused activity resumes if authorized |
| Restart | Session terminated; state lost unless checkpointed |
| Shutdown | All activity stops; no promise of execution |
| User switching | Per-user state isolated; inactive user's operations paused |

## Startup registration

1. Startup via Windows Startup folder or Run registry key (HKCU).
2. Requires explicit user installation; no automatic registration.
3. Uninstall removes all startup entries cleanly.
4. Startup registration does not require administrator (HKCU only).

## Windows service (not recommended)

1. Windows service runs in Session 0 without user login.
2. Requires administrator installation; not a default requirement.
3. Service-user communication via IPC (complex; security boundary).
4. Not recommended for Phase 10; deferred to future evaluation.

## Windows Task Scheduler

1. Scheduled tasks for time-based or event-based background work.
2. Task created with user consent; runs in user context.
3. Task triggers: on login, on idle, on event, on schedule.
4. Task execution respects power source (can be set to not run on battery).
5. Task Scheduler service must be running.

## Hybrid lifecycle (future)

1. Tray application for user-facing interaction.
2. Task Scheduler for background automation tasks.
3. IPC between tray and scheduled tasks via Phase 02 event bus.
4. Most flexible; deferred to future implementation.

## Sleep and resume handling

1. Sleep detected via WM_POWERBROADCAST (PBT_APMQUERYSUSPEND / PBT_APMRESUMEAUTOMATIC).
2. On sleep: pause background work; preserve session state; checkpoint.
3. On resume: re-verify capabilities; resume paused activity if authorized.
4. No execution during sleep; user notified of deferred work.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [POWER_AND_BATTERY.md](POWER_AND_BATTERY.md) — power events integration.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — session events.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — background resource budgets.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — session data protection.
- [AGENTS.md](../../../../AGENTS.md) — cancellation invariants.

## Documentation-only boundary

No background execution adapter, tray application, service, or scheduled task exists. All lifecycle models are proposed designs inside Markdown only. All claims UNVERIFIED.