# Battery, Power and Thermal Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design battery, power, and thermal management for Mitra System on Windows, integrating with Phase 08 automation. Cover battery state monitoring, charging status, power source detection, sleep and resume events, hibernate awareness, battery saver integration, thermal information availability, and power-aware scheduling.

Do not assume unrestricted access to thermal sensors or firmware controls.

## Battery state monitoring

1. Query battery status via GetSystemPowerStatus (Win32).
2. Return: AC online, battery charge percentage, charging/discharging, battery present flag.
3. Poll at bounded intervals; not continuous.
4. Handle systems without battery (desktop) gracefully.

## Charging status

1. AC line status: online/offline/unknown.
2. Battery charge percentage: 0–100 or 255 (no battery).
3. Charging state derived from AC online + battery present.
4. Charging status changes published as system events.

## Power source detection

1. AC vs battery power determined via GetSystemPowerStatus.
2. Metered vs unmetered not applicable to power source; see Network and Connectivity.
3. Power source changes published as system events.
4. Behavior adapts: battery-aware execution on battery; full performance on AC.

## Sleep and resume events

1. Subscribe to power broadcast via RegisterPowerSettingNotification.
2. Events: sleep entering, sleep exiting, resume, hibernate, shutdown.
3. On sleep: pause background activity; preserve session state.
4. On resume: re-verify capabilities; resume paused activity if authorized.
5. Do not promise execution during sleep/hibernate.

## Hibernate awareness

1. Hibernate state detected via power broadcast.
2. Session state checkpointed before hibernate where possible.
3. On resume from hibernate: restore session from checkpoint.
4. No guarantee of execution continuity across hibernate.

## Battery saver integration

1. Battery saver mode detected via Windows API where available.
2. On battery saver: pause non-essential background research and automation.
3. Essential operations (emergency stop, critical alerts) continue.
4. User can override battery saver behavior per operation.

## Thermal information availability

1. Thermal zone information via WMI (MSThermalZoneTemperature) or ACPI.
2. Thermal information NOT guaranteed on all systems.
3. Do not assume access to thermal sensors or firmware controls.
4. Report thermal unavailability rather than simulating data.

## Power-aware scheduling

1. CPU-intensive tasks deferred on battery.
2. Background automation reduced on battery saver.
3. Sync operations batched when on AC power.
4. Startup time and CPU usage budgets adjusted for power source.

## Behavior under power conditions

| Condition | Behavior |
|-----------|----------|
| Low battery (<20%) | Pause non-essential work; notify user |
| High CPU load | Throttle background tasks; admit only essential work |
| Sleep | Pause background activity; preserve state |
| Hibernate | Checkpoint session; resume on wake |
| Resume | Re-verify capabilities; resume if authorized |
| Unexpected shutdown | Session marked FAILED; recovery on restart |
| Battery saver | Pause non-essential background automation |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — background execution during power events.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — power-aware resource budgets.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — power events.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — battery as hardware capability.
- [AGENTS.md](../../../../AGENTS.md) — cancellation and recovery invariants.

## Documentation-only boundary

No power manager, battery monitor, or thermal sensor access exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.