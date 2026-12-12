# Connector Resource Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design connector resource profiles for Ultra Lite (4 GB RAM), Balanced (8 GB RAM), and Performance (16 GB RAM or higher). Evaluate connector process count, MCP subprocess overhead, HTTP connection pooling, background polling, cache size, sync concurrency, browser automation overhead, idle memory, network bandwidth, and retry queue growth. All resource estimates UNBENCHMARKED.

## Resource profiles

| Resource | Ultra Lite (4 GB) | Balanced (8 GB) | Performance (16 GB+) |
|----------|-------------------|-----------------|----------------------|
| Max connector processes | 2 | 5 | 10 |
| Max concurrent MCP servers | 1 | 3 | 5 |
| HTTP connection pool per connector | 2 | 5 | 10 |
| Background pollers | 1 | 3 | 5 |
| Offline cache size per connector | 10 MB | 50 MB | 200 MB |
| Sync concurrency | 1 | 3 | 5 |
| Browser automation instances | 0 (not allowed) | 1 | 2 |
| Idle memory target | Low | Low | Moderate |
| Network bandwidth | Conservative | Moderate | Generous |
| Retry queue depth | 50 | 200 | 500 |

All resource estimates UNBENCHMARKED.

## Resource-aware design principles

- Lazy connector activation: connector started only when needed.
- No MCP server started automatically at Windows login.
- Bounded concurrency and resource admission per profile.
- Connectors unloaded when idle beyond threshold.
- Sync concurrency bounded per profile.
- Browser automation restricted (not allowed on Ultra Lite).

## Resource admission

```mermaid
flowchart TD
    Req[Connector activation request]
    Check{Resource available within profile?}
    Allow[Allow activation]
    Queue[Queue activation; wait for slot]
    Deny[Deny; suggest disabling another connector]

    Req --> Check
    Check -->|within budget| Allow
    Check -->|at limit| Queue
    Check -->|exceeds hard limit| Deny
    Queue -->|slot freed| Allow
    Queue -->|timeout| Deny
```

## Resource impact factors

| Factor | Ultra Lite | Balanced | Performance |
|--------|------------|----------|-------------|
| Connector process count | Minimal | Moderate | Higher |
| MCP subprocess overhead | 1 server max | 3 servers max | 5 servers max |
| HTTP connection pooling | Small pool | Moderate pool | Large pool |
| Background polling | Minimal | Scheduled | Frequent |
| Cache size | 10 MB/connector | 50 MB/connector | 200 MB/connector |
| Sync concurrency | Serial | Bounded parallel | Higher parallel |
| Browser automation | Not permitted | 1 instance | 2 instances |
| Retry queue growth | Bounded (50) | Bounded (200) | Bounded (500) |

## Degradation under resource pressure

- Ultra Lite: connectors activated one at a time; browser automation disabled; sync serial.
- Balanced: bounded parallelism; browser automation single instance.
- Performance: higher concurrency; still bounded to prevent exhaustion.

## Documentation-only boundary

No resource monitor, admission controller, process manager, or cache manager exists. All resource estimates are UNBENCHMARKED and UNVERIFIED. No resource enforcement is implemented.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — connector manager lifecycle.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — connector category resource impact.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP subprocess overhead.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — sync concurrency and cache size.
- [BROWSER_CONNECTORS.md](BROWSER_CONNECTORS.md) — browser automation overhead.
