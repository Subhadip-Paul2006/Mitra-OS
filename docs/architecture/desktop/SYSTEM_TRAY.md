# System Tray — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, tray icon registration, or background process implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed system tray behavior for the Mitra OS desktop application: persistent tray icon, assistant status, quick chat, push-to-talk, pause/resume, active task count, privacy controls, settings, exit. Defines behavior when the main window closes; distinguishes minimizing, closing the window, and exiting the background process.

## Tray menu items

Proposed tray context menu:

| Menu item | Behavior |
|-----------|----------|
| Assistant status | Shows online / offline / listening / paused |
| Quick chat | Opens a minimal conversation window |
| Push-to-talk | Starts a voice interaction |
| Pause assistant | Pauses background processing; resumable |
| Resume assistant | Resumes after pause |
| Active task count | Shows number of running/queued tasks |
| Privacy controls | Opens privacy and permission center |
| Settings | Opens settings |
| About | Shows version and disclaimers |
| Exit | Exits the background process and closes all windows |

## Window close semantics

Three distinct operations:

| Operation | Main window | Background process | Tray icon |
|-----------|-------------|--------------------|-----------|
| Minimize | Hidden | Running | Visible |
| Close window | Closed | Running | Visible |
| Exit | Closed | Stopped | Removed |

- Closing the main window does NOT exit the background process; the assistant remains available via tray.
- Minimizing hides the window; the process continues.
- Exit stops the background process and removes the tray icon.

## Background process

- The background process owns tray icon, notifications, and scheduled task coordination.
- It communicates with Mitra Core via local IPC.
- It does not require administrator privileges for ordinary features.
- On Windows logout/sleep/resume, behavior defined in APPLICATION_LIFECYCLE.md.

## Error states

- Tray icon fails to register: notification shown; application continues via main window only.
- Background process crash: crash diagnostics UI offered on next launch (see CRASH_DIAGNOSTICS.md).

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Command Launcher](COMMAND_LAUNCHER.md)
- [Conversation Interface](CONVERSATION_INTERFACE.md)
- [Voice Interface](VOICE_INTERFACE.md)
- [Application Lifecycle](APPLICATION_LIFECYCLE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Crash Diagnostics](CRASH_DIAGNOSTICS.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
