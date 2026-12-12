# Connector Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define the Mitra Connect subsystem: a universal connector framework that lets Mitra OS discover, install, configure, connect and disconnect integrations with applications and services, through a permission-controlled, resource-efficient, locally-first architecture. All connectors remain unimplemented.

## Connector framework overview

```mermaid
flowchart TB
    subgraph UI [Mitra Shell / Management UX]
        UX[Connector management UX]
    end

    subgraph CM [Mitra Connect - Connector Manager]
        Mgr[Connector Manager]
        Reg[Connector Registry]
        Lcm[Connector Lifecycle Manager]
        Disc[Capability Discovery]
    end

    subgraph Auth [Authorization & Credentials]
        Pgw[Permission Gateway]
        Oauth[OAuth Authorization Manager]
        Broker[Credential Broker]
    end

    subgraph Adapters [Adapter Layer]
        Native[Native Application Adapter]
        Rest[REST API Adapter]
        Mcp[MCP Client]
        Browser[Browser Automation Adapter]
    end

    subgraph Sync [Sync & Cache]
        SyncEngine[Sync Engine]
        Cache[Offline Cache]
    end

    subgraph Support [Support Services]
        Events[Event Adapter]
        Rate[Rate Limit Manager]
        Recov[Error Recovery Manager]
        Obs[Connector Observability]
    end

    UX --> Mgr
    Mgr --> Reg
    Mgr --> Lcm
    Mgr --> Disc
    Mgr --> Pgw
    Pgw --> Oauth
    Oauth --> Broker
    Mgr --> Native
    Mgr --> Rest
    Mgr --> Mcp
    Mgr --> Browser
    Native --> SyncEngine
    Rest --> SyncEngine
    Mcp --> SyncEngine
    Browser --> SyncEngine
    SyncEngine --> Cache
    Mgr --> Events
    Mgr --> Rate
    Mgr --> Recov
    Mgr --> Obs
```

## Components

| Component | Responsibility |
|-----------|----------------|
| Connector Manager | Central orchestration; owns connector lifecycle, registration, and coordination with Mitra Core. |
| Connector Registry | Store of connector manifests; enables discovery, duplicate detection, trust classification, enabled/disabled state. |
| Connector Lifecycle Manager | Install, enable, disable, disconnect, revoke, uninstall transitions for each connector instance. |
| Capability Discovery | Reads manifests and advertises connector capabilities to Mitra Core and the management UX. |
| Credential Broker | Retrieves and delivers OAuth/credential material to adapters on demand; never persists to ordinary logs. |
| OAuth Authorization Manager | Executes OAuth 2.0 / 2.1 authorization code + PKCE flows, local callback handling, refresh, revocation. |
| MCP Client | Connects to MCP servers, discovers tools/resources/prompts, negotiates capabilities, enforces timeouts and cancellation. |
| Native Application Adapter | Launches and integrates with native Windows applications (e.g. Notepad) via process launch, file APIs, UI Automation when justified. |
| REST API Adapter | HTTP client for REST API connectors with connection pooling, timeouts, retries, and result validation. |
| Browser Automation Adapter | Controlled browser automation for applications without suitable APIs, with strict boundaries. |
| Sync Engine | Incremental/full sync, offline mutation queues, conflict detection, checkpoints, tombstones, backoff. |
| Offline Cache | Read-through cache with freshness and retention policies; separates offline state from live sync. |
| Event Adapter | Emits connector events to Mitra Tasks (new calendar event, issue assignment, Slack match, etc.). |
| Permission Gateway | Enforces read/write separation, scope minimization, explicit approval for high-impact actions. |
| Rate Limit Manager | Tracks per-connector and per-provider rate limits; enforces free-tier restrictions. |
| Error Recovery Manager | Classifies errors, manages retries/backoff, idempotency, partial failure recovery. |
| Connector Observability | Logs connector lifecycle, sync state, auth events, errors; excludes credentials from logs. |

## Subsystem boundaries

Mitra Connect depends on but does not own these subsystems:

```mermaid
flowchart LR
    CM[Mitra Connect]
    Core[Mitra Core]
    Brain[Mitra Brain]
    Voice[Mitra Voice]
    Memory[Mitra Memory Phase 04]
    Tasks[Mitra Tasks]
    Research[Mitra Research]
    Code[Mitra Code]
    System[Mitra System]
    Health[Mitra Health]

    CM -.->|event bus / config| Core
    CM -.->|intent routing / context| Brain
    CM -.->|voice commands / events| Voice
    CM -.->|preferences / restricted memory| Memory
    CM -.->|scheduled connector tasks| Tasks
    CM -.->|research sources / citations| Research
    CM -.->|repository / code context| Code
    CM -.->|process launch / file system| System
    CM -.->|medical data isolation| Health
```

### Boundary contracts

- **Mitra Core**: event bus, configuration, subsystem registration, lifecycle hooks. Connectors register via the subsystem registry; lifecycle is driven by Core.
- **Mitra Brain**: intent routing and context layers. Connector results feed context; connector triggers can initiate research.
- **Mitra Voice**: voice commands can enable/disable connectors or read connector data; voice events (new calendar event) may surface through voice.
- **Mitra Memory Phase 04**: connector results may be retained as user-approved long-term memory; sensitive information goes to restricted memory. Connector access does not imply indefinite retention.
- **Mitra Tasks**: connector events create scheduled tasks/reminders; connector tasks are gated by the permission gateway.
- **Mitra Research**: research workflows save authorized sources to Drive; citation and source provenance tracked.
- **Mitra Code**: repository/PR/issue context from GitHub connector; code review integration.
- **Mitra System**: process launch for native adapters, file system access, Windows Credential Manager/DPAPI.
- **Mitra Health**: medical data from connectors routes to restricted memory; clinical review boundary.

## Connector lifecycle states

```mermaid
stateDiagram-v2
    [*] --> Installed
    Installed --> Disabled : disable
    Disabled --> Installed : enable
    Installed --> AuthRequired : connect / OAuth required
    AuthRequired --> Authenticated : authorize succeeds
    Authenticated --> AuthRequired : token expired / revoked
    Authenticated --> Online : ready
    Online --> Syncing : sync started
    Syncing --> Online : sync complete
    Syncing --> Offline : network lost
    Offline --> Online : network restored
    Online --> PendingChanges : offline mutations queued
    PendingChanges --> Syncing : sync resumed
    Online --> Conflict : conflicting changes
    Conflict --> Online : resolved manually / auto
    Online --> RateLimited : quota exhausted
    RateLimited --> Online : backoff complete
    Online --> Error : unrecoverable error
    Error --> Online : recovery / retry
    Error --> Revoked : credentials revoked
    Revoked --> AuthRequired : re-authenticate
    Online --> Disconnected : disconnect
    Disconnected --> AuthRequired : reconnect
    Disconnected --> [*] : uninstall
```

## Documentation-only boundary

No connector manager, registry, adapter, sync engine, credential broker, or OAuth implementation exists. All interfaces are illustrative Rust trait sketches inside Markdown only (see [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md)). No live OAuth, no credential storage, no connector API calls, no account access.

## Cross-references

- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — connector categories and feasibility.
- [CONNECTOR_MANIFESTS.md](CONNECTOR_MANIFESTS.md) — manifest schema.
- [CONNECTOR_REGISTRY.md](CONNECTOR_REGISTRY.md) — registration and discovery.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP client design.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth and credential storage.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — sync engine and state machine.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — threat model and controls.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
- [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) — end-to-end scenarios.
