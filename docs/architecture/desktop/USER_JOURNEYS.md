# User Journeys — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI implementation, Mermaid validation, or user testing is performed by this document. All proposed functionality remains UNIMPLEMENTED. Mermaid diagrams are documented conceptually; CLI validation is BLOCKED (see Phase 12 handover and validation report).

## Purpose

Document the required user journeys for the Mitra OS desktop application: at least 30 scenarios with Mermaid diagrams and acceptance criteria. All journeys are proposed; none validated.

## Required user journeys (32)

| # | Journey | Acceptance criteria |
|---|---------|---------------------|
| 1 | First launch | Onboarding runs; no permissions granted silently |
| 2 | Skip optional onboarding | Optional steps skippable; core features usable |
| 3 | Configure voice | Microphone permission requested; voice session starts only if granted |
| 4 | Deny microphone permission | Voice feature disabled gracefully; no silent retry |
| 5 | Open chat | Conversation interface opens; empty state shown |
| 6 | Stream an answer | Response streams; stop indicator visible |
| 7 | Stop generation | Stream stops; "stopped" shown; retry available |
| 8 | Switch model | Model selection persists; new model used |
| 9 | Lose network connection | Offline state shown; messages queued |
| 10 | Resume offline | Queued messages sent when online; retry available |
| 11 | Open tray | Tray menu opens; status shown |
| 12 | Close main window | Window closes; background process continues; tray visible |
| 13 | Exit background service | Process stops; tray removed |
| 14 | Trigger command palette | Palette opens via shortcut/tray/UI; commands searchable |
| 15 | Approve a task | Task runs after explicit approval; logged |
| 16 | Deny a task | Task not run; denial logged |
| 17 | Cancel automation | Cancellation requested; confirmed cancellation shown separately |
| 18 | Review coding diff | Diff shown; approve/reject per file |
| 19 | Review research citations | Citations shown; unverified claims labeled |
| 20 | Revoke a connector | Connector revoked; access removed; logged |
| 21 | Delete a memory | Memory deleted; deletion confirmed; logged |
| 22 | Change language | UI language changes; persists across sessions |
| 23 | Enable high contrast | High contrast applied; UI readable |
| 24 | Restore settings | Settings restored; migration logged |
| 25 | Detect an update | Update available notification shown |
| 26 | Reject unsigned update | Unsigned update not installed; user alerted |
| 27 | Recover from crash | Safe restart offered; recovery prompt shown |
| 28 | Uninstall application | Application removed; data-retention choice offered |
| 29 | Delete local user data | Data deleted; deletion confirmed; keys required for encrypted data |
| 30 | Operate under 4 GB RAM pressure | UI remains responsive; Ultra Lite profile active |
| 31 | Display a sensitive notification safely | Lock screen shows generic indicator; content hidden |
| 32 | Handle unsupported hardware capability | Unsupported feature visibly identified; graceful degradation |

## Mermaid diagrams

Each journey has a proposed Mermaid sequence diagram (conceptual). Mermaid CLI validation is BLOCKED in this environment (node command denial); diagrams manually reviewed only. Validation counts: 0 discovered, 0 validated, 0 failures (blocked).

Example journey (First launch) — conceptual Mermaid:

```
sequenceDiagram
    participant U as User
    participant D as Desktop Shell
    participant O as Onboarding
    participant P as Permission Gate
    U->>D: First launch
    D->>O: Show onboarding
    O->>U: Steps 1-10 (optional steps skippable)
    O->>P: Request permissions only if granted
    P-->>U: Approve/Deny per permission
    D->>U: Home dashboard; no silent permission grants
```

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Onboarding](ONBOARDING.md)
- [Voice Interface](VOICE_INTERFACE.md)
- [System Tray](SYSTEM_TRAY.md)
- [Command Launcher](COMMAND_LAUNCHER.md)
- [Automation Dashboard](AUTOMATION_DASHBOARD.md)
- [Coding Workspace](CODING_WORKSPACE.md)
- [Research Workspace](RESEARCH_WORKSPACE.md)
- [Connector Management](CONNECTOR_MANAGEMENT.md)
- [Memory Explorer](MEMORY_EXPLORER.md)
- [Update Architecture](UPDATE_ARCHITECTURE.md)
- [Crash Diagnostics](CRASH_DIAGNOSTICS.md)
- [Installation and Packaging](INSTALLATION_PACKAGING.md)
- [Accessibility](ACCESSIBILITY.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [UI Security](UI_SECURITY.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
