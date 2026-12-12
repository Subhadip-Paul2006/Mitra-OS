# Phase 12 architecture views

**Status: proposed design, not implemented runtime.** These Archify architecture artifacts were authored from the Phase 12 desktop documentation. Mermaid diagrams and detailed contracts remain in the owning Markdown files under `docs/architecture/desktop/`.

**HTML generation is BLOCKED** by the node command safety classifier (all `node` commands beyond `node --version` are rate-limited). The `.html` output files referenced below cannot be generated in this phase. Only the `.architecture.json` source artifacts are available.

| View | Archify artifact | Authored specification |
|---|---|---|
| Desktop architecture | [JSON](desktop-architecture.architecture.json) | [DESKTOP_ARCHITECTURE.md](../../desktop/DESKTOP_ARCHITECTURE.md) |
| Navigation and modules | [JSON](navigation-modules.architecture.json) | [INFORMATION_ARCHITECTURE.md](../../desktop/INFORMATION_ARCHITECTURE.md) |
| Conversation and voice | [JSON](conversation-voice.architecture.json) | [CONVERSATION_INTERFACE.md](../../desktop/CONVERSATION_INTERFACE.md), [VOICE_INTERFACE.md](../../desktop/VOICE_INTERFACE.md) |
| System tray | [JSON](system-tray.architecture.json) | [SYSTEM_TRAY.md](../../desktop/SYSTEM_TRAY.md) |
| Automation dashboard | [JSON](automation-dashboard.architecture.json) | [AUTOMATION_DASHBOARD.md](../../desktop/AUTOMATION_DASHBOARD.md) |
| Coding workspace | [JSON](coding-workspace.architecture.json) | [CODING_WORKSPACE.md](../../desktop/CODING_WORKSPACE.md) |
| Privacy and permissions | [JSON](privacy-permissions.architecture.json) | [PRIVACY_PERMISSION_CENTER.md](../../desktop/PRIVACY_PERMISSION_CENTER.md) |
| Installer architecture | [JSON](installer-architecture.architecture.json) | [INSTALLATION_PACKAGING.md](../../desktop/INSTALLATION_PACKAGING.md) |
| Update lifecycle | [JSON](update-lifecycle.architecture.json) | [UPDATE_ARCHITECTURE.md](../../desktop/UPDATE_ARCHITECTURE.md) |
| Application lifecycle | [JSON](application-lifecycle.architecture.json) | [APPLICATION_LIFECYCLE.md](../../desktop/APPLICATION_LIFECYCLE.md) |
| Resource-aware UI | [JSON](resource-aware-ui.architecture.json) | [PERFORMANCE_PROFILES.md](../../desktop/PERFORMANCE_PROFILES.md) |
| UI security | [JSON](ui-security.architecture.json) | [UI_SECURITY.md](../../desktop/UI_SECURITY.md) |
| User journeys | [JSON](user-journeys.architecture.json) | [USER_JOURNEYS.md](../../desktop/USER_JOURNEYS.md) |

No private data or credentials are intended in these static artifacts. All 13 artifacts are proposed architecture documentation; none are implemented. See the [Archify workflow](../../../development/ARCHIFY_WORKFLOWS.md).
