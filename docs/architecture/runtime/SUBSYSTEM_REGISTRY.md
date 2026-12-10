# Subsystem registration and discovery

**Status: PROPOSED.** The checked-in [subsystem registry](../../../registry/subsystems.toml) owns stable logical identifiers. Future runtime descriptors declare version, capabilities, dependencies, required permissions, resource estimate, network need, offline mode, initialization needs, health and lifecycle state. A descriptor is not proof that a module exists.

```mermaid
flowchart LR
    Descriptor[Descriptor] --> Schema[Validate schema and signature]
    Schema --> DAG[Check dependency DAG]
    DAG --> Policy[Check permission and resource needs]
    Policy --> Registry[Register capability]
    Registry --> Discovery[Read-only discovery]
```

Static Rust registration is the initial candidate: easier dependency audit and fewer ABI risks. Dynamic native loading is deferred; external workers and MCP servers must cross authenticated, scoped IPC and are never loaded into Core memory merely because they advertise a capability. Providers and connectors are adapters, not Core dependencies. Unknown or duplicate capability IDs fail closed. Optional modules may fail without stopping essential local controls.

```mermaid
sequenceDiagram
    participant Client
    participant Registry
    participant Policy
    Client->>Registry: Discover capability and version
    Registry->>Policy: Check visibility for caller
    Policy-->>Registry: Allowed subset
    Registry-->>Client: Available, degraded or absent
```

```mermaid
stateDiagram-v2
    [*] --> Registered
    Registered --> Initializing: admitted request
    Initializing --> Ready: health check passed
    Ready --> Degraded: dependency or quota lost
    Degraded --> Ready: recovered
    Ready --> Stopping: idle or shutdown
    Degraded --> Stopping: disabled
    Stopping --> Registered: released
    Initializing --> Failed: init error
    Failed --> Registered: bounded reset
```

```mermaid
flowchart TB
    Voice[Mitra Voice] --> Core[Mitra Core contract]
    Brain[Mitra Brain] --> Core
    Connect[Mitra Connect] --> Core
    Tasks[Mitra Tasks] --> Core
    System[Mitra System] --> Core
    Research[Mitra Research] --> Connect
    Research --> Brain
```

Arrows show dependencies, not permission grants. Future modules register through the descriptor and capability interface without editing unrelated dispatch logic. Future acceptance requires cycle, missing dependency, duplicate ID, incompatible version, optional crash and capability visibility tests. See [system boundaries](../SUBSYSTEM_BOUNDARIES.md), [security](RUNTIME_SECURITY.md) and [ADR-0025](../../decisions/ADR-0025.md).
