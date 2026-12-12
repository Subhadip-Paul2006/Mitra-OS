# Failure and Recovery

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or recovery implementation is introduced by this document.

## Purpose

Design failure handling and recovery for Mitra System on Windows. Cover API unavailable, access denied, device disconnected, unsupported hardware, process crash, Windows update compatibility change, file locked, resource exhaustion, network unavailable, permission revoked, and user cancellation.

Define deterministic failure classification. Never report an action as successful without verifying the relevant postcondition.

## Failure classifications

| Classification | Description | Examples | Recovery |
|---------------|-------------|----------|----------|
| API_UNAVAILABLE | Windows API not available on this version | WMI on Windows 10 Home | Degrade gracefully; report limitation |
| ACCESS_DENIED | Permission denied by Windows ACL | Protected folder write | Report reason; offer approval path |
| DEVICE_DISCONNECTED | Hardware device no longer present | USB microphone unplugged | Fallback to default; publish event |
| UNSUPPORTED_HARDWARE | Hardware feature not supported | Brightness on external monitor | Explain limitation; suggest alternative |
| PROCESS_CRASH | Component process crashed | Audio adapter process crash | Restart from checkpoint |
| WINDOWS_UPDATE | Windows update changed API behavior | API deprecated in new build | Re-verify capability; degrade if needed |
| FILE_LOCKED | File locked by another process | Document open in Word | Report locked; suggest retry |
| RESOURCE_EXHAUSTION | CPU/RAM/disk budget exceeded | Memory budget reached | Throttle; queue; notify user |
| NETWORK_UNAVAILABLE | Network not reachable | Wi-Fi disconnected | Offline queue; retry on reconnect |
| PERMISSION_REVOKED | User revoked permission | Mic permission revoked | Stop operation; require re-approval |
| USER_CANCELLATION | User cancelled operation | Emergency stop | Checkpoint; stop; preserve state |

## Failure handling principles

1. **Deterministic classification**: Every failure classified into one of the above categories.
2. **No false success**: Never report an action as successful without verifying the postcondition.
3. **Graceful degradation**: Unavailable features reported as limitations, not simulated.
4. **User notification**: User notified of failures with clear reason and suggested action.
5. **Checkpoint recovery**: State checkpointed before operations where possible.
6. **No silent failures**: All failures logged and reported.

## Recovery procedures

### API unavailable

1. Detect API failure (ERROR_PROC_NOT_FOUND, E_NOINTERFACE, etc.).
2. Check capability registry for alternative API.
3. If no alternative: report limitation; degrade gracefully.
4. User notified of missing capability.

### Access denied

1. Detect ERROR_ACCESS_DENIED.
2. Verify permission check was performed.
3. Report reason to user; offer approval path if applicable.
4. No privilege escalation attempted.

### Device disconnected

1. Detect device removal via WM_DEVICECHANGE.
2. Fallback to system default device.
3. Publish device-disconnected event to System Event Router.
4. User offered option to select new device.

### Unsupported hardware

1. Detect via capability registry (failure classification).
2. Explain limitation to user; do not claim success.
3. Suggest alternative (Windows Settings, vendor support).

### Process crash

1. Detect process exit with non-zero code.
2. Restart component from last checkpoint.
3. If crash repeats: mark component FAILED; notify user.
4. Partial state preserved; user can resume from checkpoint.

### Windows update compatibility change

1. Detect API behavior change (new error codes, changed semantics).
2. Re-verify capability against updated Windows version.
3. Degrade gracefully if capability no longer available.
4. User notified of compatibility change.

### File locked

1. Detect ERROR_SHARING_VIOLATION or ERROR_LOCK_VIOLATION.
2. Report locked file with owning process (if available).
3. Suggest retry after releasing application.
4. No forced unlock.

### Resource exhaustion

1. Detect budget exceeded (CPU, RAM, disk, network).
2. Throttle or reject new operations.
3. Notify user of resource pressure.
4. Suggest closing other applications or upgrading.

### Network unavailable

1. Detect connectivity loss via NCSI or network events.
2. Switch to offline mode; queue operations.
3. Retry queued operations on reconnection (if authorized).
4. User notified of offline status.

### Permission revoked

1. Detect permission revocation via Permission Gateway.
2. Stop active operations requiring the revoked permission.
3. Require re-approval for reinstatement.
4. User notified of revocation.

### User cancellation

1. Detect cancellation via emergency stop or cancel request.
2. Checkpoint state where possible.
3. Stop all eligible work; preserve completed results.
4. Resume from checkpoint after cancellation (if user requests).

## Postcondition verification

Every operation verifies its postcondition before reporting success:

| Operation | Postcondition |
|-----------|--------------|
| Write file | File exists at path; content matches expected |
| Delete file | File no longer exists (or in Recycle Bin) |
| Create process | Process running with expected PID |
| Terminate process | Process no longer running |
| Change volume | Volume level matches requested value |
| Change brightness | Brightness level matches requested value (if supported) |

If postcondition not verified: report failure, not success.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API failure modes.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — capability failure classification.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource exhaustion.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — session recovery.
- [CHECKPOINTS_AND_ROLLBACK.md](../../coding/CHECKPOINTS_AND_ROLLBACK.md) — checkpointing (Phase 09).
- [AGENTS.md](../../../../AGENTS.md) — cancellation and recovery invariants.

## Documentation-only boundary

No recovery manager, failure classifier, or checkpoint system exists. All procedures are proposed designs inside Markdown only. All claims UNVERIFIED.