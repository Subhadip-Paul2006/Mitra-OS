# Phase 10 Implementation Contract

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document. All code examples are inside Markdown only.

## Purpose

Define proposed Rust module boundaries and illustrative Rust traits for the Mitra System layer (Phase 10). This contract is a design reference for future implementation only. No code is compiled or executed.

## Module boundaries

### Windows Integration Layer (Mitra Core)

| Module | Responsibility |
|--------|---------------|
| Windows Integration Gateway | Entry point for Windows integration requests |
| System Capability Registry | Versioned hardware/OS capability registry |
| Permission Gateway | Non-LLM permission gate for system operations |
| Process Manager | Process discovery, launch, monitoring, termination |
| Window Manager | Window discovery, focus, positioning, UI Automation |
| File System Adapter | File/directory operations, Explorer integration |
| Clipboard Adapter | Clipboard read/write with protection |
| Audio Device Adapter | Microphone/speaker discovery, volume, mute |
| Display Adapter | Monitor discovery, DPI, brightness feasibility |
| Power Manager | Battery monitoring, sleep/resume, power-aware scheduling |
| Network Adapter | Connectivity monitoring, adapter discovery |
| Hardware Monitor | CPU/RAM/disk monitoring |
| Notification Adapter | Windows notifications |
| Hotkey Manager | Keyboard shortcuts, global hotkeys |
| Session Lifecycle Manager | User-session lifecycle, login/logout, lock/unlock |
| Background Execution Adapter | Tray, startup, services, Task Scheduler |
| Security Broker | UAC boundaries, ACL checks, integrity levels |
| Resource Admission Controller | CPU/RAM/disk/network budgets |
| System Event Router | Event contracts for system events |
| Audit Manager | Audit events and metrics |

## Illustrative Rust traits (conceptual only)

```rust
// Conceptual only — not implemented

pub trait WindowsPermissionGate {
    async fn check_system_permission(
        &self,
        permission: SystemPermission,
    ) -> Result<(), PermissionError>;

    async fn request_elevation(
        &self,
        operation: ElevatedOperation,
    ) -> Result<ElevationGrant, ElevationError>;
}

pub trait ProcessManager {
    async fn enumerate_processes(&self) -> Result<Vec<ProcessInfo>, ProcessError>;
    async fn launch_process(&self, command: AllowedCommand) -> Result<ProcessHandle, ProcessError>;
    async fn terminate_process(&self, pid: ProcessId) -> Result<(), ProcessError>;
    async fn get_process_resources(&self, pid: ProcessId) -> Result<ProcessResources, ProcessError>;
}

pub trait FileSystemAdapter {
    async fn read_file(&self, path: CanonicalPath) -> Result<FileContent, FileSystemError>;
    async fn write_file(&self, path: CanonicalPath, content: Vec<u8>) -> Result<(), FileSystemError>;
    async fn delete_file(&self, path: CanonicalPath) -> Result<(), FileSystemError>;
    async fn canonicalize_path(&self, path: &Path) -> Result<CanonicalPath, FileSystemError>;
}

pub trait WindowManager {
    async fn enumerate_windows(&self) -> Result<Vec<WindowInfo>, WindowError>;
    async fn set_foreground_window(&self, handle: WindowHandle) -> Result<(), WindowError>;
    async fn inspect_element(&self, handle: WindowHandle) -> Result<UIElement, WindowError>;
}

pub trait CapabilityRegistry {
    fn check_capability(&self, capability_id: CapabilityId) -> Result<CapabilityState, CapabilityError>;
    fn register_capability(&mut self, capability: CapabilityDefinition) -> Result<(), CapabilityError>;
}

pub trait ResourceAdmissionController {
    async fn admit_operation(
        &self,
        operation: ResourceOperation,
    ) -> Result<AdmissionDecision, ResourceError>;
}

pub trait SystemEventRouter {
    fn subscribe<F>(&mut self, category: EventCategory, handler: F) -> Result<SubscriptionId, EventError>
    where F: Fn(SystemEvent) + Send + Sync;
    fn publish(&self, event: SystemEvent) -> Result<(), EventError>;
}
```

## Windows API adapters (conceptual)

| Adapter | Windows API | Safety contract |
|---------|-------------|-----------------|
| Process creation | CreateProcess | `unsafe`; argument validation required |
| File operations | CreateFile/ReadFile/WriteFile | Safe wrapper; ACL checked before call |
| Window enumeration | EnumWindows | Safe; read-only |
| UI Automation | IUIAutomation (COM) | `unsafe`; COM initialization required |
| Audio endpoints | IMMDeviceEnumerator (COM) | `unsafe`; COM initialization required |
| Power status | GetSystemPowerStatus | Safe; read-only |
| Network adapters | GetAdaptersAddresses | Safe; read-only |
| Brightness | IOCTL monitor (OEM-specific) | `unsafe`; not universally available |

## Capability registry contracts

| Capability | Required permission | Approval policy | Degradation |
|------------|--------------------|-----------------|-------------|
| Process launch | command:allowlist | Interactive | Reject if not allowlisted |
| File write | workspace:write | Interactive | Checkpoint before write |
| File delete | workspace:destroy | Interactive + confirm | Recycle Bin |
| Volume change | hw:audio:write | Interactive | Reverse on failure |
| Brightness change | hw:display:write | Interactive | Explain if unavailable |
| Microphone access | hw:audio:mic | Interactive + consent | No default activation |
| Camera access | hw:video:camera | Interactive + consent | Not activated by default |

## Permission checks

- Permission Gateway is the final authority; no module may bypass it.
- Read and write operations require separate permissions.
- Destructive operations require interactive confirmation.
- Elevated operations require separate approval; no UAC bypass.
- Permission revocation stops active operations immediately.

## Process operations (conceptual)

- Process discovery: enumerate user-owned processes; session isolation.
- Process launch: allowlisted commands only; argument validation.
- Process termination: graceful shutdown first; forced termination as fallback with approval.
- Child processes: inherit subset of parent permissions; terminated on parent cancellation.
- Timeout: bounded by resource profile; process tree killed on timeout.

## File operations (conceptual)

- Read: workspace-authorized paths only; canonicalization before access.
- Write: atomic via temp file + rename; checkpoint before write.
- Delete: Recycle Bin (soft delete); permanent delete requires stronger confirmation.
- Locked files: fail with reason; no forced unlock.
- Reparse points: resolved and verified before access; symlink attacks rejected.

## Window operations (conceptual)

- Window discovery: EnumWindows with UIPI respect.
- Focus change: SetForegroundWindow with interactive approval.
- UI element inspection: UI Automation with interactive approval.
- Input simulation: SendInput with interactive + confirmation; no secure desktop access.

## Hardware interfaces (conceptual)

- Audio: Core Audio APIs (IMMDeviceEnumerator, IAudioEndpointVolume).
- Display: EnumDisplayMonitors, GetDeviceCaps; brightness best-effort.
- Power: GetSystemPowerStatus, RegisterPowerSettingNotification.
- Network: GetAdaptersAddresses, NCSI.

## System event contracts (conceptual)

- Event categories: application, file, device, network, power, session, resource, window, audio.
- Event fields: ID, source, timestamp, category, action, target, metadata, authorization, sequence.
- Deduplication: same source + action + target within debounce window.
- Authorization: events do not grant permissions; source must hold required permission.

## Background lifecycle (conceptual)

- User-session process: primary model; stops on logout.
- Tray application: secondary model; user session only.
- Startup registration: HKCU only; explicit user installation.
- Task Scheduler: for scheduled background tasks.
- No Windows service: not a default requirement.
- No execution while powered off.

## Cancellation

- Emergency cancellation available at any time.
- Cancellation propagates to all components and child processes.
- Checkpoint taken before cancellation where possible.
- Resume from checkpoint after cancellation.

## Error classifications

| Error | Meaning | Recovery |
|-------|---------|----------|
| API_UNAVAILABLE | Windows API not available | Degrade gracefully |
| ACCESS_DENIED | Permission denied | Report reason; offer approval |
| DEVICE_DISCONNECTED | Hardware removed | Fallback to default |
| UNSUPPORTED_HARDWARE | Feature not supported | Explain limitation |
| PROCESS_CRASH | Component crashed | Restart from checkpoint |
| FILE_LOCKED | File locked by another process | Report; suggest retry |
| RESOURCE_EXHAUSTION | Budget exceeded | Throttle; queue; notify |
| PERMISSION_REVOKED | Permission revoked | Stop; require re-approval |
| USER_CANCELLATION | User cancelled | Checkpoint; stop; preserve |

## Security invariants

- No credentials in source, examples, logs, graphs, or commits.
- Workspace isolation enforced after Windows path canonicalization.
- No automatic UAC bypass or elevation.
- Administrator access not a default requirement.
- Unsupported capabilities reported, not simulated.
- Every privileged operation auditable.

## Resource admission

- Bounded component concurrency per resource profile (Ultra Lite/Balanced/Performance).
- All resource budgets UNBENCHMARKED.
- No automatic resource purchase.

## Future tests

- Unit tests: permission gate decisions, capability checks, admission decisions.
- Integration tests: process lifecycle, file operations with ACL checks, event delivery.
- Security tests: UAC boundary, path traversal resistance, symlink attack prevention.
- Performance benchmarks: UNBENCHMARKED pending target-device validation.

## Implementation order

1. Windows Integration Gateway and Permission Gateway
2. System Capability Registry
3. Process Manager with allowlists
4. File System Adapter with canonicalization
5. Resource Admission Controller
6. System Event Router
7. Power Manager and Battery monitoring
8. Audio Device Adapter and Display Adapter
9. Window Manager and UI Automation
10. Network Adapter and Hardware Monitor
11. Session Lifecycle Manager
12. Background Execution Adapter
13. Security Broker and Audit Manager
14. Notification Adapter and Hotkey Manager
15. Clipboard Adapter

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [PROCESS_MANAGEMENT.md](PROCESS_MANAGEMENT.md) — process management.
- [FILE_SYSTEM_INTEGRATION.md](FILE_SYSTEM_INTEGRATION.md) — file system integration.
- [WINDOW_MANAGEMENT.md](WINDOW_MANAGEMENT.md) — window management.
- [AUDIO_HARDWARE.md](AUDIO_HARDWARE.md) — audio hardware.
- [DISPLAY_AND_GRAPHICS.md](DISPLAY_AND_GRAPHICS.md) — display and graphics.
- [POWER_AND_BATTERY.md](POWER_AND_BATTERY.md) — power and battery.
- [NETWORK_AND_CONNECTIVITY.md](NETWORK_AND_CONNECTIVITY.md) — network and connectivity.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — hardware capability registry.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — action risk levels.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — background lifecycle.
- [LOW_MEMORY_ARCHITECTURE.md](LOW_MEMORY_ARCHITECTURE.md) — low-memory architecture.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource admission.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — system events.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — privacy.
- [FAILURE_AND_RECOVERY.md](FAILURE_AND_RECOVERY.md) — failure and recovery.
- [ADR-0109.md](../../decisions/ADR-0109.md) — technology adoption policy.
- [AGENTS.md](../../../../AGENTS.md) — engineering invariants.

## Documentation-only boundary

All traits and contracts are illustrative sketches inside Markdown only. No Rust source, crate, dependency, Windows API implementation, or system behavior is implemented. All components explicitly marked UNIMPLEMENTED.