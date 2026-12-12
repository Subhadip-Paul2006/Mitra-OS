# Display and Graphics

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design display and graphics integration for Mitra System on Windows. Cover monitor discovery, multi-monitor handling, resolution inspection, DPI awareness, display scaling, brightness control feasibility, display power state, GPU discovery, and GPU resource monitoring.

Differentiate internal laptop displays from external monitors, hardware brightness controls from software overlays. Do not promise universal brightness adjustment.

## Monitor discovery

1. Enumerate display monitors via EnumDisplayMonitors (Win32).
2. Return monitor metadata: handle, name, bounds, working area, primary flag.
3. Get monitor capabilities via GetMonitorInfo and GetDeviceCaps.
4. Handle enumeration failures gracefully; report limitation.

## Multi-monitor handling

1. Support multiple monitors with independent coordinate spaces.
2. Identify primary monitor; secondary monitors positioned relative to primary.
3. Handle monitor addition/removal via WM_DISPLAYCHANGE.
4. No assumption about monitor arrangement; user-configurable.

## Resolution inspection

1. Query current resolution via GetDeviceCaps or EnumDisplaySettings.
2. Return width, height, refresh rate, color depth.
3. Read-only; no resolution changes without explicit user authorization.

## DPI awareness

1. Query DPI per monitor via GetDpiForMonitor (Windows 10 1607+).
2. Process DPI awareness declared per component.
3. UI scales appropriately per monitor DPI.
4. Mixed-DPI environments supported where possible.

## Display scaling

1. Query display scaling percentage from Windows settings.
2. Scaling applied to UI elements; no modification of system scaling.
3. Read-only inspection; scaling changes require user action in Windows Settings.

## Brightness control feasibility

| Approach | Feasibility | Notes |
|----------|-------------|-------|
| Hardware brightness (IOCTL monitor) | Limited | Requires monitor support; not universal |
| Software overlay | Possible | Dims content; does not reduce backlight |
| Windows brightness slider | Read-only | Via Windows Settings; not programmatically guaranteed |

Brightness control is NOT universally available. If brightness control is unavailable, Mitra must explain the limitation instead of claiming success. No assumption of hardware brightness control.

## Display power state

1. Query display power state via GetDevicePowerState.
2. Detect display on/off/standby via WM_POWERBROADCAST (PBT_POWERSETTINGCHANGE).
3. Read-only; no display power state changes without authorization.
4. Power state changes published as system events.

## GPU discovery

1. Enumerate GPU adapters via DXGI or WMI (Win32_VideoController).
2. Return GPU metadata: name, vendor, driver version, VRAM (dedicated/shared).
3. Integrated vs discrete GPU distinction.
4. Handle systems without dedicated GPU (target: no dedicated GPU).

## GPU resource monitoring

1. GPU usage monitoring via WMI or performance counters (best-effort).
2. GPU memory usage: dedicated and shared.
3. Read-only; no GPU resource control.
4. UNBENCHMARKED; may not be available on all systems.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [POWER_AND_BATTERY.md](POWER_AND_BATTERY.md) — display power state integration.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — GPU as hardware capability.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — display metadata privacy.

## Documentation-only boundary

No display adapter, brightness control, or GPU monitoring exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.