# Windows API and Rust FFI Strategy

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Research official Windows APIs and Rust ecosystem support for the Mitra System layer. Evaluate Win32, Windows Runtime (WinRT), Windows SDK, COM, WMI, PowerShell integration boundaries, and the Rust `windows` ecosystem. For each interface, document supported Windows versions, required privileges, API stability, Rust integration, performance overhead, failure behavior, security implications, and licensing considerations.

Prefer documented stable APIs. Do not invent unsupported capabilities. All API evaluations are UNVERIFIED.

## Windows API categories

### Win32 API

| Aspect | Detail |
|--------|--------|
| Supported Windows versions | Windows 10, Windows 11 (x64) |
| Required privileges | Varies by API; most user-level operations require no elevation |
| API stability | Stable, long-term supported |
| Rust integration | Via `windows` crate bindings |
| Performance overhead | Low; native calls |
| Failure behavior | Returns HRESULT/Win32 error codes |
| Security implications | Subject to Windows ACL and UAC |
| Licensing | Windows SDK; part of Windows OS |

Commonly used Win32 areas: process management (CreateProcess, TerminateProcess), file operations (CreateFile, ReadFile, WriteFile), window management (EnumWindows, GetForegroundWindow), clipboard (OpenClipboard, GetClipboardData), audio (Core Audio APIs), display (EnumDisplayMonitors, GetDeviceCaps), power (GetSystemPowerStatus), network (GetAdaptersAddresses), hardware monitoring (WMI, Performance Counters).

### Windows Runtime (WinRT)

| Aspect | Detail |
|--------|--------|
| Supported Windows versions | Windows 10, Windows 11 |
| Required privileges | Varies; some APIs require app package identity |
| API stability | Stable within Windows version |
| Rust integration | Via `windows-rs` WinRT bindings |
| Performance overhead | Moderate; COM interop layer |
| Failure behavior | Returns HRESULT |
| Security implications | App container sandbox; capability declarations |
| Licensing | Windows SDK |

WinRT areas: notifications (Toast notifications), file picker, camera access (MediaCapture), geolocation, sensors.

### COM (Component Object Model)

| Aspect | Detail |
|--------|--------|
| Supported Windows versions | Windows 10, Windows 11 |
| Required privileges | Varies by COM component |
| API stability | Stable |
| Rust integration | Via `windows` crate COM support; manual `unsafe` required |
| Performance overhead | Moderate; COM marshaling |
| Failure behavior | Returns HRESULT |
| Security implications | COM security; authentication levels |
| Licensing | Windows SDK |

COM areas: Shell automation, WMI, Windows Update, Task Scheduler, Accessibility (UI Automation).

### Windows Management Instrumentation (WMI)

| Aspect | Detail |
|--------|--------|
| Supported Windows versions | Windows 10, Windows 11 |
| Required privileges | Administrator for some classes; standard user for read-only |
| API stability | Stable but deprecated in favor of CIM/WsMan |
| Rust integration | Via COM bindings (`windows` crate); complex |
| Performance overhead | High; WMI queries are expensive |
| Failure behavior | Returns WMI error codes |
| Security implications | WMI namespace security; admin access for writes |
| Licensing | Windows SDK |

WMI areas: hardware inventory, process monitoring, power management, network adapters.

### PowerShell integration boundaries

| Aspect | Detail |
|--------|--------|
| Supported Windows versions | Windows 10, Windows 11 |
| Required privileges | Varies by cmdlet; execution policy may restrict |
| API stability | Stable |
| Rust integration | Via `std::process::Command` to invoke `powershell.exe` |
| Performance overhead | High; process startup + interpreter |
| Failure behavior | Process exit code + stderr/stdout |
| Security implications | Execution policy; script signing; command injection risk |
| Licensing | Part of Windows |

PowerShell should be used sparingly and only for administrative queries where no native API exists. Script execution must be user-authorized.

## Rust `windows` ecosystem evaluation

| Criterion | Assessment |
|-----------|------------|
| Crate | `windows` (Microsoft-maintained) |
| License | MIT |
| Maintenance | Actively maintained by Microsoft |
| Native Windows build | Yes; MSVC target supported |
| End-user toolchain requirements | No C toolchain required for consumers |
| Resource fit | Bindings only; no runtime overhead |
| Offline-first | Yes; no network required |
| Coverage | Extensive Win32, WinRT, COM bindings |

The `windows` crate is the preferred Rust binding for Windows APIs. All usage must follow ADR-0109 technology adoption policy.

## Native C/C++ interoperability

| Criterion | Assessment |
|-----------|------------|
| Required | Only where `windows` crate lacks bindings |
| Build complexity | Requires C toolchain; not acceptable for end users |
| Preferred approach | Use `windows` crate bindings instead of custom C/C++ |
| FFI safety | Any custom FFI requires documented `unsafe` contracts |

No mandatory C/C++ toolchain for end users. Custom FFI is discouraged.

## Windows security APIs

| API | Purpose | Privileges |
|-----|---------|------------|
| GetNamedSecurityInfo / SetNamedSecurityInfo | ACL inspection and modification | Owner or admin |
| CheckTokenMembership | Elevation check | Standard user |
| GetUserDefaultUILanguage | Locale query | Standard user |
| ImpersonateLoggedOnUser | User impersonation | Requires token privileges |
| RevertToSelf | Revert impersonation | Standard user |

No automatic UAC bypass. Administrator access is not a default installation requirement.

## Interface evaluation matrix

| Interface | Stable | Rust-ready | Low-overhead | Safe-default | Recommended |
|-----------|--------|------------|--------------|--------------|-------------|
| Win32 process | Yes | Yes | Yes | Yes | Yes |
| Win32 file | Yes | Yes | Yes | Yes | Yes |
| Win32 window | Yes | Yes | Yes | Yes | Yes |
| Win32 clipboard | Yes | Yes | Yes | Yes | Yes |
| WinRT notifications | Yes | Yes | Moderate | Yes | Yes |
| WMI hardware | Partial | Complex | No | Partial | No (fallback) |
| PowerShell | Yes | Via process | No | No | No (sparse) |
| Custom COM | Yes | Unsafe | Moderate | No | No |
| Custom FFI | Yes | Unsafe | Moderate | No | No |

## API selection policy

1. Prefer Win32 APIs via the `windows` crate for user-level operations.
2. Use WinRT for notifications and modern Windows features.
3. Use WMI only as fallback for hardware inventory where no Win32 alternative exists.
4. Avoid PowerShell for routine operations; user-authorized only for administrative queries.
5. Avoid custom COM and custom FFI; documented `unsafe` contracts required if unavoidable.
6. Never use undocumented APIs as core dependencies.
7. All API usage must respect Windows ACL, UAC, and integrity levels.

## Cross-references

- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — Rust FFI boundaries and unsafe contracts.
- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [PROCESS_MANAGEMENT.md](PROCESS_MANAGEMENT.md) — process management API usage.
- [FILE_SYSTEM_INTEGRATION.md](FILE_SYSTEM_INTEGRATION.md) — file system API usage.
- [WINDOW_MANAGEMENT.md](WINDOW_MANAGEMENT.md) — window management API usage.
- [AUDIO_HARDWARE.md](AUDIO_HARDWARE.md) — audio API usage.
- [DISPLAY_AND_GRAPHICS.md](DISPLAY_AND_GRAPHICS.md) — display API usage.
- [POWER_AND_BATTERY.md](POWER_AND_BATTERY.md) — power API usage.
- [NETWORK_AND_CONNECTIVITY.md](NETWORK_AND_CONNECTIVITY.md) — network API usage.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — hardware capability detection.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows security and permissions.
- [ADR-0109.md](../../decisions/ADR-0109.md) — technology adoption policy.

## Documentation-only boundary

No Windows API bindings, FFI code, or Rust source exists. All API evaluations are proposed research inside Markdown only. All claims UNVERIFIED.