# Windows Compatibility Matrix

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or compatibility implementation is introduced by this document.

## Purpose

Create a compatibility matrix covering Windows 10, Windows 11, Home, Pro, Enterprise, x64, ARM64 (future evaluation only), standard user, administrator, laptop, desktop, multi-monitor systems, and battery-powered systems.

Clearly distinguish verified support, planned support, and unsupported configurations. All claims UNVERIFIED.

## Operating system compatibility

| Configuration | Status | Notes |
|--------------|--------|-------|
| Windows 10 x64 | Planned | Target platform; UNVERIFIED |
| Windows 11 x64 | Planned | Target platform; UNVERIFIED |
| Windows 10 Home | Planned | Standard user; UNVERIFIED |
| Windows 10 Pro | Planned | Standard + administrator; UNVERIFIED |
| Windows 10 Enterprise | Planned | Domain-joined; UNVERIFIED |
| Windows 11 Home | Planned | Standard user; UNVERIFIED |
| Windows 11 Pro | Planned | Standard + administrator; UNVERIFIED |
| Windows 11 Enterprise | Planned | Domain-joined; UNVERIFIED |
| Windows ARM64 | Future evaluation | Not a target platform; UNVERIFIED |
| Windows Server | Unsupported | Not a target platform |

## User account compatibility

| Configuration | Status | Notes |
|--------------|--------|-------|
| Standard user | Planned | Default; no elevation assumed; UNVERIFIED |
| Administrator | Planned | Elevation on request; UAC respected; UNVERIFIED |
| Domain user | Planned | Group policy may restrict; UNVERIFIED |
| Guest account | Unsupported | Not a target configuration |

## Hardware compatibility

| Configuration | Status | Notes |
|--------------|--------|-------|
| Laptop | Planned | Battery, sleep/resume; UNVERIFIED |
| Desktop | Planned | AC power; UNVERIFIED |
| Single monitor | Planned | Baseline; UNVERIFIED |
| Multi-monitor | Planned | Independent coordinate spaces; UNVERIFIED |
| Battery-powered | Planned | Power-aware scheduling; UNVERIFIED |
| No dedicated GPU | Planned | Target platform; software rendering; UNVERIFIED |
| Dedicated GPU | Planned | Optional; UNVERIFIED |
| 4 GB RAM | Planned | Ultra Lite profile; UNVERIFIED |
| 8 GB RAM | Planned | Balanced profile; UNVERIFIED |
| 16 GB+ RAM | Planned | Performance profile; UNVERIFIED |

## Feature compatibility

| Feature | Windows 10 | Windows 11 | Notes |
|---------|-----------|-----------|-------|
| Process management | Planned | Planned | Win32 APIs; UNVERIFIED |
| File system | Planned | Planned | NTFS, UNC, long paths; UNVERIFIED |
| Window management | Planned | Planned | UIPI restrictions; UNVERIFIED |
| UI Automation | Planned | Planned | COM-based; UNVERIFIED |
| Audio (Core Audio) | Planned | Planned | WASAPI; UNVERIFIED |
| Display (monitors) | Planned | Planned | EnumDisplayMonitors; UNVERIFIED |
| Brightness control | Limited | Limited | Hardware-dependent; UNVERIFIED |
| Battery/power | Planned | Planned | GetSystemPowerStatus; UNVERIFIED |
| Network connectivity | Planned | Planned | NCSI; UNVERIFIED |
| Wi-Fi capability | Planned | Planned | Read-only assessment; UNVERIFIED |
| Bluetooth capability | Planned | Planned | Read-only assessment; UNVERIFIED |
| Hotkeys | Planned | Planned | RegisterHotKey; UNVERIFIED |
| Startup registration | Planned | Planned | HKCU only; UNVERIFIED |
| Windows service | Unsupported | Unsupported | Not a default requirement |
| Task Scheduler | Planned | Planned | User context tasks; UNVERIFIED |

## Verification status

| Category | Verified | Planned | Unsupported |
|----------|----------|---------|-------------|
| OS versions | 0 | 8 | 2 |
| User accounts | 0 | 3 | 1 |
| Hardware configs | 0 | 9 | 1 |
| Features | 0 | 14 | 1 |

All "Planned" items are UNVERIFIED pending target-device testing.

## Known limitations

1. No dedicated GPU: target platform; GPU monitoring best-effort.
2. 4 GB RAM: Ultra Lite profile; aggressive memory management required.
3. Administrator not assumed: elevated operations require explicit approval.
4. UAC boundary respected: no bypass attempted.
5. No driver installation: kernel-level access not available.
6. No service installation: user-session process only.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API availability by version.
- [LOW_MEMORY_ARCHITECTURE.md](LOW_MEMORY_ARCHITECTURE.md) — 4 GB RAM profile.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — session lifecycle.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — capability detection.
- [SECURITY_THREAT_MODEL.md](SECURITY_THREAT_MODEL.md) — security by configuration.

## Documentation-only boundary

No compatibility tester, version checker, or feature probe exists. All compatibility claims are proposed inside Markdown only. All claims UNVERIFIED.