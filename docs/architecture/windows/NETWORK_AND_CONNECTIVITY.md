# Network and Connectivity

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design network and connectivity monitoring for Mitra System on Windows. Cover network connectivity monitoring, adapter discovery, connection status, Wi-Fi capability assessment, Bluetooth capability assessment, network changes, metered connections, offline detection, and reconnection events.

Document permission and platform constraints. Avoid implementing network scanning or privileged adapter manipulation by default.

## Network connectivity monitoring

1. Query connectivity via Network Connectivity Status Indicator (NCSI) or GetAdaptersAddresses.
2. Return: connected, limited, no connectivity, unknown.
3. Poll at bounded intervals; not continuous.
4. Connectivity changes published as system events.

## Adapter discovery

1. Enumerate network adapters via GetAdaptersAddresses.
2. Return adapter metadata: name, description, MAC (read-only), status, speed, type (Ethernet/Wi-Fi/Bluetooth).
3. MAC addresses treated as hardware identifiers; subject to privacy policy.
4. No privileged adapter manipulation; read-only enumeration.

## Connection status

1. Per-adapter status: connected, disconnected, media disconnected.
2. IPv4/IPv6 address assignment read-only.
3. Default gateway and DNS read-only.
4. No modification of network configuration.

## Wi-Fi capability assessment

1. Wi-Fi presence detected via adapter type enumeration.
2. Wi-Fi signal strength read-only where available.
3. Wi-Fi network scanning NOT performed by default.
4. Wi-Fi credentials NOT accessed or stored.
5. Wi-Fi capability reported as available/unavailable/unknown.

## Bluetooth capability assessment

1. Bluetooth presence detected via adapter enumeration.
2. Bluetooth device pairing NOT performed by default.
3. Bluetooth device discovery NOT performed by default.
4. Bluetooth capability reported as available/unavailable/unknown.

## Network changes

1. Subscribe to network change events via NetworkListManager (COM) or WMI.
2. Events: connection established, connection lost, adapter added/removed.
3. Network changes published to System Event Router with deduplication.
4. Debounced to avoid notification storms.

## Metered connections

1. Metered connection status via NCSI or GetPerAdapterInfo.
2. On metered: defer background downloads, reduce sync frequency.
3. User can override metered behavior per operation.
4. Metered status changes published as system events.

## Offline detection

1. Offline detected when no network adapter reports connectivity.
2. Offline mode: queue operations for later execution.
3. Offline queue persisted per Phase 08 persistence/recovery architecture.
4. Reconnection triggers queued operation processing.

## Reconnection events

1. Network reconnection detected via network change events.
2. On reconnection: re-verify capabilities; process offline queue if authorized.
3. Reconnection published as system event.
4. No automatic data sync without user authorization.

## Permission and platform constraints

| Constraint | Policy |
|------------|--------|
| Network scanning | Not performed by default |
| Adapter configuration | Not modified |
| Wi-Fi credentials | Not accessed or stored |
| Bluetooth pairing | Not performed |
| Raw socket access | Not used |
| Elevated network ops | Require separate approval |
| Cross-subnet scanning | Not performed |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI and COM boundaries.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — network events.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — offline/online behavior.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — network adapter as hardware capability.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — network metadata privacy.

## Documentation-only boundary

No network adapter, connectivity monitor, or network scanner exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.