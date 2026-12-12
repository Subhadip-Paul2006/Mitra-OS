# Process and Application Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design process and application management for Mitra System on Windows. Cover process discovery, application launch, process monitoring, process termination, foreground application detection, resource consumption monitoring, process ownership verification, child process management, and timeout/cancellation.

Distinguish process types: user-owned, system, protected, elevated, and other users' processes. Do not assume Mitra can terminate arbitrary processes. Define safe termination and approval policies.

## Process types

| Type | Description | Access level |
|------|-------------|--------------|
| User-owned | Processes started by the current user | Read + controlled terminate |
| System | Windows system services and processes | Read-only |
| Protected | Protected processes (anti-malware, DRM) | Read-only; no terminate |
| Elevated | Administrator-elevated processes | Read-only; terminate requires approval |
| Other users | Processes owned by different Windows users | Read-only; isolated by session |

## Process discovery

1. Enumerate user-owned processes via Windows API (EnumProcesses, NtQuerySystemInformation, or WMI fallback).
2. Filter by session ID to respect user-session boundaries.
3. Exclude protected processes from enumeration where access is denied.
4. Return process metadata: PID, name, path, user, session, start time, CPU/memory usage.
5. Handle access denied gracefully; report limitation rather than simulating data.

## Application launch

1. Validate command against allowlist (defined in Permission Gateway).
2. Validate arguments for injection patterns (shell metacharacters, path traversal).
3. Check workspace authorization if the application operates on files.
4. Launch via CreateProcess with appropriate creation flags (CREATE_SUSPENDED optional for inspection).
5. Associate process with the requesting session for lifecycle tracking.
6. Return process handle and metadata; no automatic interaction with the launched process.

## Process monitoring

1. Poll process state at bounded intervals (not continuous).
2. Track CPU, memory, disk I/O, and handle count per process.
3. Detect process exit and publish System Event Router event.
4. Respect resource budgets from Resource Admission Controller.
5. Stop monitoring when process exits or session is cancelled.

## Process termination

Safe termination policy:

1. User-owned processes: graceful termination (WM_CLOSE first, then TerminateProcess fallback) with user approval.
2. System processes: no termination; read-only access.
3. Protected processes: no termination; access denied reported.
4. Elevated processes: termination requires separate approval; UAC boundary respected.
5. Other users' processes: no termination; session isolation enforced.
6. Child processes: terminated as part of parent process tree on cancellation.
7. Timeout: process execution bounded by resource profile; timeout kills process tree.

No assumption that Mitra can terminate arbitrary processes.

## Foreground application detection

1. Query foreground window via GetForegroundWindow (Win32).
2. Map window to owning process via GetWindowThreadProcessId.
3. Respect secure desktop and elevated application boundaries (UIPI).
4. Report limited metadata for protected/elevated windows (title only, no content).
5. Do not interact with password fields or secure dialogs.

## Resource consumption monitoring

1. CPU usage: percentage over bounded sampling window.
2. Memory: working set and private bytes.
3. Disk I/O: read/write bytes per second.
4. Handle count: to detect handle leaks.
5. All monitoring is read-only; no modification of process resource limits.

## Process ownership verification

1. Verify process owner matches requesting user via GetProcessUser or token comparison.
2. Cross-session access denied by default.
3. Elevated process operations require separate approval.
4. Ownership verified before any write or terminate operation.

## Child process management

1. Child processes inherit a strict subset of parent permissions.
2. Child processes tracked by parent session for lifecycle management.
3. On parent cancellation, child process tree is terminated.
4. Child processes cannot elevate privileges beyond parent.

## Timeout and cancellation

1. Command execution bounded by resource profile (Ultra Lite: 30s, Balanced: 60s, Performance: 120s).
2. On timeout: process tree killed; partial results preserved.
3. On cancellation: graceful shutdown requested; fallback to termination after grace period.
4. Checkpoint taken before cancellation where possible.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — action risk levels.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource admission.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — process events.
- [AGENTS.md](../../../../AGENTS.md) — cancellation and recovery invariants.

## Documentation-only boundary

No process manager, process discovery, launch, monitoring, or termination exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.