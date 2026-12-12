# Information Architecture — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code or navigation implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed desktop navigation hierarchy, responsive layouts, keyboard navigation, and empty states for the Mitra OS desktop application. Health is optional and feature-gated.

## Navigation hierarchy

```
Desktop Shell
├── Home (Dashboard)
│   ├── Assistant status
│   ├── Recent conversations
│   ├── Active tasks
│   ├── Scheduled automations
│   ├── Resource usage summary
│   ├── Important notifications
│   ├── Connected services
│   ├── Model availability
│   ├── Privacy status
│   └── Quick actions
├── Chat (Conversation Interface)
├── Voice (Voice Interaction Panel)
├── Tasks (Task Activity Center)
├── Automations (Automation Dashboard)
├── Research (Research Workspace)
├── Code (Coding Workspace)
├── Memory (Memory Explorer)
├── Connectors (Connector Manager)
├── Models (Model Management Panel)
├── Notifications (Notification Center)
├── Settings (Settings Manager)
├── Privacy (Privacy and Permission Center)
└── Diagnostics (Crash Diagnostics UI)
    └── Health (Health Feature Gate — optional, disabled by default)
```

## Navigation rules

- Health is optional and feature-gated: not visible until explicitly authorized by the user.
- Health cannot be reached from general navigation without explicit authorization.
- All top-level modules are reachable from Home via quick actions or the command launcher.
- Keyboard navigation is available for every module (see Accessibility.md).
- Every module defines empty, loading, error, offline, and unavailable states.

## Responsive layouts

Layout behavior adapts to window size:

| Window size | Layout behavior |
|-------------|-----------------|
| Full desktop | Persistent left navigation rail + main content area + optional right details panel |
| Compact | Left navigation collapses to icons; main content full width |
| Minimized/tray | No main window; system tray controller exposes status and quick actions |

No breakpoint numbers are fabricated; responsive behavior is defined qualitatively and left to future implementation.

## Keyboard navigation

- Every interactive element reachable via keyboard.
- Tab order follows visual flow.
- Escape closes dialogs and dismisses overlays.
- Global command launcher has a configurable keyboard shortcut (subject to Phase 10 hotkey permissions).
- Focus is never trapped without an explicit escape path.

## Empty states

Every module defines an empty state with:
- Clear message describing absence of content.
- Primary action to create/add content where applicable.
- Secondary action to learn more or dismiss.
- No placeholder data presented as real.

## Module summary

| Module | Entry point | Empty state | Error state | Offline state |
|--------|-------------|-------------|-------------|---------------|
| Home | Dashboard | No recent activity | Load failure | Cached status only |
| Chat | New conversation | No conversations | Stream failure | Queued messages |
| Voice | Voice panel | No voice session | Microphone error | Voice unavailable |
| Tasks | Task list | No tasks | Load failure | Cached tasks |
| Automations | Automation list | No automations | Load failure | Cached automations |
| Research | New session | No sessions | Search failure | Cached results |
| Code | Repository picker | No repositories | Load failure | Offline |
| Memory | Memory search | No memories | Load failure | Cached memories |
| Connectors | Connector list | No connectors | Load failure | Offline |
| Models | Model list | No models | Load failure | Cached models |
| Notifications | Notification list | No notifications | Load failure | Cached notifications |
| Settings | Settings view | N/A | Save failure | Offline |
| Privacy | Permission list | No permissions | Load failure | Offline |
| Diagnostics | Diagnostics view | No diagnostics | Load failure | Offline |

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Dashboard](DASHBOARD.md)
- [Conversation Interface](CONVERSATION_INTERFACE.md)
- [Voice Interface](VOICE_INTERFACE.md)
- [System Tray](SYSTEM_TRAY.md)
- [Command Launcher](COMMAND_LAUNCHER.md)
- [Accessibility](ACCESSIBILITY.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
