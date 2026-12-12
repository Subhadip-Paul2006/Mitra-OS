# Desktop Architecture — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, GUI code, installer, system setting change, or registry modification is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

This document defines the proposed Mitra OS desktop application architecture: a Windows-native personal AI interface layer for Windows 10/11 x64. Mitra OS is a desktop application layer, not a Windows replacement. All components are proposed architecture documentation.

## Desktop product principles

The following invariants govern the proposed desktop design. Each maps to future tests (see REQUIREMENTS_TRACEABILITY.md and UI_SECURITY.md).

| # | Invariant | Future test |
|---|-----------|-------------|
| 1 | Mitra OS is a desktop application layer, not a Windows replacement | Scope boundary test |
| 2 | Ordinary features work without administrator privileges | Admin-free operation test |
| 3 | Users understand when AI is listening | Listening indicator test |
| 4 | Users understand when AI is executing actions | Action execution indicator test |
| 5 | Sensitive actions require appropriate confirmation | Confirmation gate test |
| 6 | User permissions are revocable | Revocation test |
| 7 | Cloud processing is transparent | Cloud transparency test |
| 8 | Local-first behavior is clear | Local-first test |
| 9 | Background activity is observable | Background activity test |
| 10 | Every automation is cancellable where technically feasible | Cancellation test |
| 11 | Application degrades gracefully offline | Offline degradation test |
| 12 | Interface remains responsive under resource pressure | Responsiveness test |
| 13 | Health features isolated and disabled until separately authorized | Health feature gate test |
| 14 | Desktop UI does not bypass core security policy | Security bypass test |
| 15 | Accessibility is a design requirement | Accessibility test |
| 16 | Installation does not silently change system settings | Silent settings test |
| 17 | Updates preserve user data | Update data preservation test |
| 18 | Uninstallation provides clear data-retention choices | Uninstall data choice test |
| 19 | Diagnostics avoid exposing secrets | Diagnostic redaction test |
| 20 | Unsupported features are visibly identified | Unsupported feature flag test |

## Proposed conceptual components

- **Desktop Application Shell** — top-level container hosting the main window, system tray, and global command launcher; owns application lifecycle.
- **Main Window Manager** — manages main window creation, minimization, restoration, and close/exit semantics.
- **System Tray Controller** — persistent tray icon, assistant status, quick chat, push-to-talk, pause/resume, settings, exit.
- **Global Command Launcher** — lightweight command palette invoked by configurable keyboard shortcut, tray action, or desktop UI action.
- **Conversation Interface** — streaming AI conversation with Markdown rendering, tool execution indicators, model selection, citations.
- **Voice Interaction Panel** — wake-word status, push-to-talk, microphone selection, listening indicator, transcription preview.
- **Task Activity Center** — active, queued, scheduled, paused, failed tasks; cancellation, retry, approval requests.
- **Automation Dashboard** — scheduled automations, execution history, approval requests, logs.
- **Memory Explorer** — searchable memory with provenance, correction, deletion, retention controls.
- **Connector Manager** — available connectors, connected accounts, permissions, connection status, revocation.
- **Coding Workspace** — repository selection, workspace authorization, coding plan, agent activity, diff review, checkpoints.
- **Research Workspace** — research sessions, source lists, citation viewer, search progress, evidence summaries.
- **Health Feature Gate** — optional health interface, disabled by default, explicitly authorized.
- **Notification Center** — task completion, approval requests, scheduled reminders, errors, security alerts.
- **Settings Manager** — language, theme, accessibility, voice, models, privacy, connectors, notifications.
- **Privacy and Permission Center** — centralized permission request, approval, denial, expiration, revocation, audit history.
- **Model Management Panel** — available local models, authorized cloud providers, capability info, resource requirements, quotas.
- **Account and Identity Manager** — local user profile, optional cloud identity, Windows account boundaries, session locking.
- **Local IPC Client** — communicates with Mitra Core over local IPC; does not expose core services beyond their contracts.
- **Application Lifecycle Manager** — first launch, normal startup, background startup, window close, tray-only mode, shutdown, crash recovery, restart, sleep/resume.
- **Installer and Update Coordinator** — installer/uninstaller coordination, update discovery, manifest verification, rollback.
- **Diagnostics and Recovery UI** — crash detection, diagnostic bundles, privacy redaction, safe restart, recovery UI.

## Trust-boundary diagram (conceptual)

```
[ User ] <==> [ Desktop Application Shell ]
                               ||
        +----------------------+----------------------+
        |                      |                      |
[ System Tray ]        [ Global Command Launcher ]  [ Main Window ]
        |                      |                      |
        +----------------------+----------------------+
                               ||
                       [ Local IPC Client ]
                               ||
                  +------------+------------+
                  |                         |
           [ Mitra Core (Phases 02-11) ]  [ OS / Windows ]
                  |                         |
         [ Permission Gate ]           [ User Session ]
         [ Model Gateway ]           [ Tray / Notifications ]
         [ Scheduler ]               [ File System ]
         [ Memory System ]           [ Network ]
```

Trust boundaries:
- **Desktop Shell ↔ Mitra Core**: local IPC only; core owns permission gate, model gateway, scheduler, memory.
- **Desktop Shell ↔ OS**: tray icons, Windows notifications, global hotkeys (subject to Phase 10 hotkey permissions); no silent privilege escalation.
- **Desktop Shell ↔ User**: all AI listening/execution indicated; all sensitive actions require confirmation.

## Integration with existing phases

The desktop UI does NOT duplicate the AI gateway, scheduler, permission engine, or memory system. It consumes them via local IPC:

- Phase 02: core runtime architecture (task lifecycle, cancellation, event model, permission gate, audit)
- Phase 03: AI intelligence architecture (model gateway, structured outputs, quota management)
- Phase 04: memory architecture (restricted medical memory domain)
- Phase 05: voice architecture (multilingual EN/HI/BN)
- Phase 06: connectors architecture (calendar, OAuth, MCP trust boundaries)
- Phase 07: research architecture (source provenance, citation verification)
- Phase 08: automation architecture (scheduling, human approvals, notification delivery)
- Phase 09: coding agent architecture (workspace authorization, diff review)
- Phase 10: Windows security model (UAC, ACL, integrity levels, hotkey permissions)
- Phase 11: Mitra Health subsystem (isolated, disabled until separately authorized)

## Documentation-only boundary

No Rust source, Cargo changes, crates, runtime dependencies, GUI code, installers, or system setting changes. All proposed functionality is UNIMPLEMENTED.

## Cross-references

- [GUI Framework Feasibility](GUI_FRAMEWORK_FEASIBILITY.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Dashboard](DASHBOARD.md)
- [Conversation Interface](CONVERSATION_INTERFACE.md)
- [Voice Interface](VOICE_INTERFACE.md)
- [System Tray](SYSTEM_TRAY.md)
- [Command Launcher](COMMAND_LAUNCHER.md)
- [Automation Dashboard](AUTOMATION_DASHBOARD.md)
- [Coding Workspace](CODING_WORKSPACE.md)
- [Research Workspace](RESEARCH_WORKSPACE.md)
- [Memory Explorer](MEMORY_EXPLORER.md)
- [Connector Management](CONNECTOR_MANAGEMENT.md)
- [Model Management](MODEL_MANAGEMENT.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Notification Center](NOTIFICATION_CENTER.md)
- [Settings](SETTINGS.md)
- [Onboarding](ONBOARDING.md)
- [Account and Identity](ACCOUNT_IDENTITY.md)
- [Application Lifecycle](APPLICATION_LIFECYCLE.md)
- [Installation and Packaging](INSTALLATION_PACKAGING.md)
- [Update Architecture](UPDATE_ARCHITECTURE.md)
- [Backup, Restore and Uninstall](BACKUP_RESTORE_UNINSTALL.md)
- [Crash Diagnostics](CRASH_DIAGNOSTICS.md)
- [Accessibility](ACCESSIBILITY.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [UI Security](UI_SECURITY.md)
- [User Journeys](USER_JOURNEYS.md)
- [Technology Feasibility](TECHNOLOGY_FEASIBILITY.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Implementation Contract](IMPLEMENTATION_CONTRACT.md)
- [Phase 12 Roadmap](../../roadmap/PHASE_12.md)
- [Phase 12 Handover](../../handovers/PHASE_12_HANDOVER.md)
- [Engineering constitution](../../../AGENTS.md)
