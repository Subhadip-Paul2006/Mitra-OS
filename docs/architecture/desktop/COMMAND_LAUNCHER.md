# Command Launcher — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, global hotkey registration, or launcher implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed lightweight global command palette for the Mitra OS desktop application: invocation via configurable keyboard shortcut, tray action, or desktop UI action; features include search commands, open application modules, start approved tasks, search recent activity, trigger voice interaction. Integrates with Phase 10 hotkey permissions. Does not assume all global shortcuts are available.

## Invocation methods

| Method | Trigger | Notes |
|--------|---------|-------|
| Keyboard shortcut | Configurable hotkey | Subject to Phase 10 hotkey permissions; not all shortcuts guaranteed available |
| Tray action | Tray menu "Open command launcher" | Always available when tray visible |
| Desktop UI action | Button in header / home | Available when main window open |

## Features

- **Search commands**: fuzzy search over available commands and modules.
- **Open application modules**: navigate to any top-level module (chat, voice, tasks, settings, etc.).
- **Start approved tasks**: launch a task that has already been approved by the permission gate.
- **Search recent activity**: find recent conversations, tasks, files, connectors.
- **Trigger voice interaction**: start push-to-talk or wake-word session.

## Permission boundaries

- Global shortcuts require user configuration; no silent registration.
- Not all global shortcuts are available on all systems; conflicts resolved by user choice.
- Starting a task from the launcher does not bypass the permission gate; consequential actions still require confirmation.

## Error states

- Shortcut conflict: "Shortcut in use" with alternative-suggestion action.
- Launcher fails to open: fallback to tray or desktop UI action.
- No results: "No matches" with suggestion to browse modules.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [System Tray](SYSTEM_TRAY.md)
- [Automation Dashboard](AUTOMATION_DASHBOARD.md)
- [Phase 10 Windows Security Model](../../security/PERMISSION_MODEL.md) — hotkey permissions (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
