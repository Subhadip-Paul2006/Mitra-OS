# Implementation Contract — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust source, crate, dependency, GUI code, or implementation is added by this document. All illustrative code stays inside Markdown. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed implementation contract for the Mitra OS desktop application: proposed Rust module boundaries, GUI framework adapter, IPC contracts, UI state model, tray interface, conversation streaming, voice UI, task activity model, permission center, installer contracts, update contracts, lifecycle management, accessibility requirements, security invariants, resource budgets, future unit tests, future integration tests, future UI tests, future performance benchmarks, implementation order.

## Proposed Rust module boundaries (illustrative)

```
mitra-desktop/
├── shell/           # Desktop application shell, window management
├── tray/            # System tray controller
├── launcher/        # Global command launcher
├── chat/            # Conversation interface
├── voice/           # Voice interaction panel
├── tasks/           # Task activity center
├── automations/     # Automation dashboard
├── code/            # Coding workspace
├── research/        # Research workspace
├── memory/          # Memory explorer
├── connectors/      # Connector manager
├── models/          # Model management panel
├── privacy/         # Privacy and permission center
├── notifications/   # Notification center
├── settings/        # Settings manager
├── onboarding/      # Onboarding flow
├── account/         # Account and identity manager
├── lifecycle/       # Application lifecycle manager
├── installer/       # Installer and update coordinator
├── diagnostics/     # Crash diagnostics UI
├── ipc/             # Local IPC client (to Mitra Core)
├── security/        # UI security (sanitization, validation)
├── accessibility/   # Accessibility adapters
└── perf/            # Performance profile adapters
```

Each module is proposed; boundaries subject to change during implementation.

## GUI framework adapter (illustrative trait)

```rust
// Illustrative only — not implemented
pub trait DesktopShell {
    fn show_main_window(&self) -> Result<(), ShellError>;
    fn hide_main_window(&self) -> Result<(), ShellError>;
    fn exit_application(&self) -> Result<(), ShellError>;
    fn show_tray_icon(&self) -> Result<(), ShellError>;
    fn hide_tray_icon(&self) -> Result<(), ShellError>;
}
```

## IPC contracts (illustrative)

The desktop shell communicates with Mitra Core over local IPC. The IPC client does not expose core services beyond their contracts.

```rust
// Illustrative only — not implemented
pub enum IpcRequest {
    GetAssistantStatus,
    StartConversation { prompt: String },
    StopGeneration,
    ListTasks,
    CancelTask { task_id: TaskId },
    ApproveTask { task_id: TaskId },
    DenyTask { task_id: TaskId },
    GetPermissions,
    GrantPermission { category: PermissionCategory },
    RevokePermission { category: PermissionCategory },
    GetModelList,
    SelectModel { model_id: ModelId },
}

pub enum IpcResponse {
    AssistantStatus { status: String },
    ConversationStarted { stream_id: StreamId },
    TaskList { tasks: Vec<TaskInfo> },
    PermissionList { permissions: Vec<PermissionInfo> },
    ModelList { models: Vec<ModelInfo> },
    Error { message: String },
}
```

## UI state model (illustrative)

```rust
// Illustrative only — not implemented
pub enum UiState {
    Loading,
    Ready,
    Offline,
    Error { message: String },
}

pub struct ConversationState {
    pub messages: Vec<Message>,
    pub is_streaming: bool,
    pub model: Option<ModelId>,
    pub routing: RoutingVisibility, // local / cloud
}

pub enum RoutingVisibility {
    Local,
    Cloud,
}

pub enum MessageSource {
    Model,
    Tool { tool_name: String },
    System,
}
```

## Tray interface (illustrative)

```rust
// Illustrative only — not implemented
pub trait TrayController {
    fn show_status(&self, status: AssistantStatus);
    fn set_paused(&self, paused: bool);
    fn set_task_count(&self, count: u32);
    fn show_quick_chat(&self);
    fn exit(&self) -> Result<(), TrayError>;
}
```

## Permission center (illustrative)

```rust
// Illustrative only — not implemented
pub enum PermissionCategory {
    Microphone,
    Camera,
    FileAccess,
    ApplicationControl,
    BrowserAccess,
    Connector,
    CloudProcessing,
    Automation,
    CodingWorkspace,
    SensitiveData,
}

pub struct PermissionRequest {
    pub category: PermissionCategory,
    pub purpose: String,
    pub expires_at: Option<DateTime>,
}

pub trait PermissionCenter {
    fn request(&self, request: PermissionRequest) -> Result<bool, PermissionError>;
    fn revoke(&self, category: PermissionCategory) -> Result<(), PermissionError>;
    fn is_granted(&self, category: PermissionCategory) -> bool;
}
```

## Lifecycle management (illustrative)

```rust
// Illustrative only — not implemented
pub enum LifecycleState {
    FirstLaunch,
    NormalStartup,
    BackgroundStartup,
    WindowClose,
    TrayOnly,
    Shutdown,
    Crash,
    Recovery,
    Restart,
    WindowsLogout,
    WindowsSleep,
    WindowsResume,
}

pub trait LifecycleManager {
    fn transition(&self, state: LifecycleState) -> Result<(), LifecycleError>;
    fn current_state(&self) -> LifecycleState;
}
```

## Accessibility requirements (illustrative)

- Every interactive element has an accessible name and role.
- Focus is visible and never trapped.
- Keyboard navigation reaches every feature.
- High contrast and reduced motion respected.
- Text scales with system DPI/font size.

## Security invariants

- No secrets, credentials, or health data displayed or logged by the UI.
- Markdown sanitized before rendering.
- Links require confirmation before opening.
- All IPC messages validated.
- Signed update artifacts verified before installation.
- No silent privilege escalation.
- Fail-closed on security uncertainty.

## Resource budgets (UNBENCHMARKED)

| Budget | 4 GB Ultra Lite | 8 GB Balanced | 16 GB+ Performance | Status |
|--------|-----------------|---------------|--------------------|--------|
| Idle RAM | Small | Moderate | Larger | UNBENCHMARKED |
| Active RAM | Restricted | Moderate | Larger | UNBENCHMARKED |
| Startup time | Fast | Moderate | Fast | UNBENCHMARKED |
| WebView usage | Bounded | Optional | Optional | UNBENCHMARKED |
| Background activity | Restricted | Moderate | Full | UNBENCHMARKED |

No measured results. All budgets UNBENCHMARKED.

## Future tests

### Unit tests (future)
- Shell initialization test
- Tray registration test
- Permission request/deny/revoke test
- IPC message validation test
- Markdown sanitization test
- Update signature verification test

### Integration tests (future)
- Shell + tray integration
- Chat + IPC streaming integration
- Voice + microphone permission integration
- Task + cancellation integration
- Settings + persistence integration

### UI tests (future)
- Keyboard navigation test
- Screen reader test
- High contrast test
- Error message clarity test
- Lock-screen notification privacy test

### Performance benchmarks (future)
- Cold startup benchmark
- Warm startup benchmark
- Idle RAM benchmark
- UI responsiveness benchmark
- Tray overhead benchmark

## Implementation order (proposed)

1. Desktop shell + window manager
2. System tray controller
3. Local IPC client
4. Conversation interface
5. Voice interaction panel
6. Task activity center
7. Automation dashboard
8. Coding workspace
9. Research workspace
10. Memory explorer
11. Connector manager
12. Model management panel
13. Privacy and permission center
14. Notification center
15. Settings manager
16. Onboarding flow
17. Account and identity manager
18. Application lifecycle manager
19. Installer and update coordinator
20. Crash diagnostics UI
21. Accessibility adapters
22. Performance profile adapters

Implementation order is proposed; subject to change during implementation. Requires explicit owner authorization.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [GUI Framework Feasibility](GUI_FRAMEWORK_FEASIBILITY.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [Accessibility](ACCESSIBILITY.md)
- [UI Security](UI_SECURITY.md)
- [Engineering constitution](../../../AGENTS.md)
