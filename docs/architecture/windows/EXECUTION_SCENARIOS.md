# Windows System Execution Scenarios

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by this document. All scenarios are proposed contracts, not implemented behavior.

## Purpose

Document end-to-end execution scenarios for the Mitra System layer (Phase 10). Each scenario describes a Windows system interaction from request through completion, including permissions, capability checks, execution, and recovery. Scenarios are illustrative and UNBENCHMARKED against target hardware.

## Representative scenario flow

```mermaid
sequenceDiagram
    participant U as Owner
    participant G as Windows Integration Gateway
    participant P as Permission Gateway
    participant C as Component
    participant A as Windows API
    participant E as System Event Router
    U->>G: Request operation
    G->>P: Check permission
    P-->>G: Permit / deny
    G->>C: Execute within bounds
    C->>A: Invoke Windows API
    A-->>C: Result
    C->>E: Publish event
    E-->>U: Outcome
```

## Scenario 1: Open an authorized application

1. User requests to open an application via CLI or voice.
2. Windows Integration Gateway validates intent and workspace authorization.
3. Permission Gateway checks `command:allowlist` permission.
4. Process Manager validates command against allowlist.
5. Process Manager launches application via CreateProcess.
6. Process metadata returned to user.
7. Session transitions to COMPLETED.

## Scenario 2: Switch between windows

1. User requests to switch to a specific window.
2. Permission Gateway checks `ui:write` permission.
3. Window Manager identifies target window via EnumWindows.
4. Window Manager switches focus via SetForegroundWindow (with UIPI respect).
5. Focus change event published to System Event Router.
6. Session transitions to COMPLETED.

## Scenario 3: Search local files

1. User requests file search within workspace.
2. Permission Gateway checks `workspace:read` permission.
3. File System Adapter enumerates files matching query.
4. Reparse points resolved; paths canonicalized; workspace boundary enforced.
5. Search results returned (paths only; no content).
6. Session transitions to COMPLETED.

## Scenario 4: Open a document

1. User requests to open a document file.
2. Permission Gateway checks `workspace:read` permission.
3. File System Adapter verifies file exists and is readable.
4. File opened via CreateFile with read access.
5. File handle returned; content not read automatically.
6. Session transitions to COMPLETED.

## Scenario 5: Request file deletion

1. User requests deletion of a file.
2. Permission Gateway checks `workspace:destroy` permission.
3. Interactive confirmation required (destructive operation).
4. File System Adapter moves file to Recycle Bin (SHFileOperation with FOF_ALLOWUNDO).
5. Deletion event published to System Event Router.
6. Session transitions to COMPLETED.

## Scenario 6: Reject unauthorized protected-folder access

1. User requests write access to C:\Windows\System32.
2. Permission Gateway checks `workspace:write` — denied (outside workspace).
3. Protected folder identified; access denied reported.
4. No elevation attempted; UAC boundary respected.
5. Session transitions to FAILED with clear reason.

## Scenario 7: Monitor CPU usage

1. User requests CPU usage monitoring.
2. Permission Gateway checks `sys:process:read` permission.
3. Resource Admission Controller samples CPU at bounded interval.
4. CPU usage reported as percentage over sampling window.
5. Monitoring stops when session ends or budget reached.
6. Session transitions to COMPLETED.

## Scenario 8: Detect low RAM

1. System event: RAM threshold crossed (from Resource Admission Controller).
2. Power Manager checks memory status via GlobalMemoryStatusEx.
3. Low RAM condition identified (<20% available).
4. Non-essential background components paused.
5. User notified of low RAM condition.
6. Session transitions to COMPLETED (monitoring continues).

## Scenario 9: Detect low battery

1. System event: battery threshold crossed (from Power Manager).
2. Power Manager queries battery status via GetSystemPowerStatus.
3. Low battery (<20%) identified.
4. Non-essential background automation paused (battery saver behavior).
5. User notified of low battery.
6. Session transitions to COMPLETED (monitoring continues).

## Scenario 10: Pause background research on battery saver

1. Battery saver mode detected via Windows API.
2. Background Execution Adapter pauses non-essential automation.
3. Essential operations (emergency stop, critical alerts) continue.
4. Battery saver event published to System Event Router.
5. User can override per operation.
6. Session transitions to COMPLETED.

## Scenario 11: Change audio output device

1. User requests to change output device.
2. Permission Gateway checks `hw:audio:write` permission.
3. Audio Device Adapter enumerates output devices via IMMDeviceEnumerator.
4. User selects target device; interactive approval.
5. Default output device set via IAudioEndpointVolume.
6. Device change event published to System Event Router.
7. Session transitions to COMPLETED.

## Scenario 12: Handle microphone disconnection

1. Device change notification via WM_DEVICECHANGE.
2. Audio Device Adapter detects microphone unplugged.
3. Fallback to system default input device (or none).
4. Disconnection event published to System Event Router.
5. User notified; offered option to select new device.
6. Session transitions to COMPLETED.

## Scenario 13: Detect monitor connection

1. Device change notification via WM_DISPLAYCHANGE.
2. Display Adapter enumerates monitors via EnumDisplayMonitors.
3. New monitor detected; metadata returned.
4. Monitor connection event published to System Event Router.
5. DPI and scaling queried for new monitor.
6. Session transitions to COMPLETED.

## Scenario 14: Attempt unsupported brightness control

1. User requests brightness adjustment.
2. Permission Gateway checks `hw:display:write` permission.
3. Hardware Capability Registry checks brightness capability.
4. Capability unavailable (no hardware brightness control).
5. Limitation explained to user; Windows Settings suggested.
6. No false success reported.
7. Session transitions to COMPLETED (with limitation reported).

## Scenario 15: Detect network disconnection

1. Network change event via NetworkListManager or NCSI.
2. Network Adapter detects connectivity loss.
3. Offline mode activated; operations queued.
4. Network disconnection event published to System Event Router.
5. User notified of offline status.
6. Session transitions to COMPLETED (monitoring continues).

## Scenario 16: Resume an offline task

1. Network reconnection detected.
2. Offline queue processed (operations authorized at queue time).
3. Reconnection event published to System Event Router.
4. Queued operations executed in order.
5. Session transitions to COMPLETED.

## Scenario 17: Handle Windows sleep

1. Sleep event via RegisterPowerSettingNotification.
2. Background Execution Adapter pauses background activity.
3. Session state checkpointed.
4. Sleep event published to System Event Router.
5. No execution during sleep.
6. Session transitions to COMPLETED (paused).

## Scenario 18: Recover after Windows restart

1. User logs in after restart.
2. Tray application starts (if registered at startup).
3. Session initialized; capabilities verified.
4. Checkpoint recovered if available.
5. User notified of resumed session.
6. Session transitions to CREATED → SCOPING → READY.

## Scenario 19: Reject an elevated operation without approval

1. User requests system settings change (requires elevation).
2. Permission Gateway checks `sys:admin:op` permission — denied.
3. Operation rejected with reason; no UAC bypass attempted.
4. User can request approval separately.
5. Session transitions to FAILED with clear reason.

## Scenario 20: Handle a locked file

1. User requests write access to a locked file.
2. File System Adapter detects ERROR_SHARING_VIOLATION.
3. Locked file reported with reason; owning process identified if available.
4. User suggested to retry after releasing application.
5. No forced unlock attempted.
6. Session transitions to FAILED with clear reason.

## Scenario 21: Detect a process crash

1. Process Manager detects child process exit with non-zero code.
2. Crash event published to System Event Router.
3. Component restarted from last checkpoint (if applicable).
4. If crash repeats: component marked FAILED; user notified.
5. Session transitions to COMPLETED (with recovery attempted).

## Scenario 22: Handle user-session switching

1. Fast user switching detected via session change event.
2. Inactive user's operations paused.
3. Active user's session initialized independently.
4. Per-user state isolated; no cross-user data access.
5. Session transitions to COMPLETED (per user).

## Scenario 23: Process an authorized global hotkey

1. User registers global hotkey via Hotkey Manager.
2. Permission Gateway checks `ui:automation` permission.
3. Hotkey registered via RegisterHotKey.
4. Hotkey press detected; action executed within permission bounds.
5. Hotkey event published to System Event Router.
6. Session transitions to COMPLETED.

## Scenario 24: Stop background activity

1. User requests emergency stop or cancellation.
2. Cancellation propagated to all active components and child processes.
3. Checkpoint taken before cancellation where possible.
4. Background activity stopped; state preserved.
5. User notified of stop.
6. Session transitions to CANCELLED.

## Scenario 25: Reject an unsafe system command

1. User requests command not on allowlist.
2. Permission Gateway checks `command:allowlist` — denied.
3. Command rejected with reason; allowlist explained.
4. No command execution attempted.
5. Session transitions to FAILED with clear reason.

## Scenario 26: Operate under 4 GB RAM pressure

1. Ultra Lite resource profile active.
2. Resource Admission Controller rejects operations exceeding memory budget.
3. Non-essential components unloaded lazily.
4. User notified of memory pressure.
5. Essential operations continue within budget.
6. Session transitions to COMPLETED (with degradation).

## Scenario 27: Handle a Windows API compatibility failure

1. API call returns unexpected error code after Windows update.
2. Failure classified as WINDOWS_UPDATE.
3. Capability re-verified against updated Windows version.
4. Degrade gracefully if capability unavailable.
5. User notified of compatibility change.
6. Session transitions to COMPLETED (with degradation).

## Scenario 28: Recover from device removal

1. Device removal detected via WM_DEVICECHANGE.
2. Fallback to system default or no device.
3. Removal event published to System Event Router.
4. User notified; offered option to select replacement.
5. Operations using the device paused until replacement selected.
6. Session transitions to COMPLETED (with degradation).

## Session state transitions per scenario

| Scenario | Primary states | Risk level | Approval required |
|----------|---------------|------------|-------------------|
| Open application | CREATED → EXECUTING → COMPLETED | Level 1 | Yes |
| Switch windows | CREATED → EXECUTING → COMPLETED | Level 1 | Yes |
| Search files | CREATED → EXECUTING → COMPLETED | Level 0 | No |
| Open document | CREATED → EXECUTING → COMPLETED | Level 0 | No |
| Delete file | CREATED → EXECUTING → COMPLETED | Level 3 | Yes + confirm |
| Reject protected folder | CREATED → FAILED | Level 0 | No |
| Monitor CPU | CREATED → COMPLETED | Level 0 | No |
| Detect low RAM | CREATED → COMPLETED | Level 0 | No |
| Detect low battery | CREATED → COMPLETED | Level 0 | No |
| Pause on battery saver | CREATED → COMPLETED | Level 1 | No |
| Change audio device | CREATED → EXECUTING → COMPLETED | Level 1 | Yes |
| Microphone disconnection | CREATED → COMPLETED | Level 0 | No |
| Detect monitor | CREATED → COMPLETED | Level 0 | No |
| Unsupported brightness | CREATED → COMPLETED | Level 1 | Yes |
| Network disconnection | CREATED → COMPLETED | Level 0 | No |
| Resume offline task | CREATED → EXECUTING → COMPLETED | Level 1 | Yes |
| Windows sleep | CREATED → COMPLETED | Level 0 | No |
| Recover after restart | CREATED → SCOPING → READY | Level 0 | No |
| Reject elevated op | CREATED → FAILED | Level 4 | No (rejected) |
| Locked file | CREATED → FAILED | Level 2 | No |
| Process crash | CREATED → COMPLETED | Level 0 | No |
| Session switching | CREATED → COMPLETED | Level 0 | No |
| Global hotkey | CREATED → EXECUTING → COMPLETED | Level 2 | Yes |
| Stop background | CREATED → CANCELLED | Level 0 | No |
| Reject unsafe command | CREATED → FAILED | Level 0 | No |
| 4 GB RAM pressure | CREATED → COMPLETED | Level 0 | No |
| API compatibility failure | CREATED → COMPLETED | Level 0 | No |
| Device removal | CREATED → COMPLETED | Level 0 | No |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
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
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — system events.
- [FAILURE_AND_RECOVERY.md](FAILURE_AND_RECOVERY.md) — failure and recovery.

## Documentation-only boundary

All scenarios are proposed contracts inside Markdown only. No system integration component exists. No Windows API implementation, no process management, no window management, no hardware control. All components explicitly marked UNIMPLEMENTED.