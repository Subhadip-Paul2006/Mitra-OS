# Connector Registry

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define the Connector Registry: the store of connector manifests that enables capability discovery, duplicate detection, trust classification, enabled/disabled state, and lifecycle coordination with Mitra Core's subsystem registry.

## Registry responsibilities

- Store validated connector manifests keyed by `connector_id`.
- Expose capability discovery to Mitra Core and the management UX.
- Detect duplicate `connector_id` registrations.
- Classify connector trust level (`trusted`, `restricted`, `untrusted`).
- Track connector state: `installed`, `enabled`, `disabled`, `disconnected`, `revoked`, `deprecated`.
- Coordinate with Mitra Core subsystem registration for lifecycle hooks.
- Persist registry state to local storage (future implementation; not a new crate).

## Registry state machine

```mermaid
stateDiagram-v2
    [*] --> Registered
    Registered --> Enabled : enable
    Enabled --> Disabled : disable
    Disabled --> Enabled : enable
    Enabled --> Disconnected : disconnect
    Disconnected --> Enabled : reconnect / reauthorize
    Enabled --> Revoked : revoke
    Revoked --> Enabled : re-authorize
    Revoked --> [*] : uninstall
    Registered --> Deprecated : deprecate
    Deprecated --> Registered : un-deprecate
    Disabled --> [*] : uninstall
    Enabled --> [*] : uninstall
    Disconnected --> [*] : uninstall
```

## Capability discovery flow

```mermaid
sequenceDiagram
    participant UX as Management UX
    participant CM as Connector Manager
    participant Reg as Connector Registry
    participant Core as Mitra Core

    UX->>CM: list connectors
    CM->>Reg: query manifests
    Reg-->>CM: manifests + states
    CM-->>UX: connector catalog
    UX->>CM: enable connector X
    CM->>Reg: set state enabled
    Reg-->>CM: acknowledged
    CM->>Core: register subsystem X
    Core-->>CM: registration accepted
    CM-->>UX: connector X enabled
```

## Trust classification

| Trust level | Meaning | Example |
|-------------|---------|---------|
| trusted | First-party, low-risk, local-only | Notepad, local files |
| restricted | External API, scoped permissions, user consent | Google Calendar (read-only) |
| untrusted | Third-party MCP server, browser automation | Community MCP server |

Trust classification gates installation, permission grants, and resource limits.

## Disabled vs disconnected vs revoked vs deleted

- **Disabled**: Connector installed but inactive; no sync, no events, credentials retained.
- **Disconnected**: Account disconnected; connector may remain installed but cannot act; cached credentials must not keep it operational.
- **Revoked**: OAuth credentials revoked at provider; future authorized access stops; local cache cleared per revocation behavior.
- **Deleted**: Connector uninstalled; local cache deleted, credentials removed, registry entry removed.

## Registry integration with Mitra Core

Connectors register as subsystems via Mitra Core's subsystem registration contract (Phase 02). The Connector Manager owns the registration handshake; Core drives enable/disable/uninstall lifecycle.

## Documentation-only boundary

No registry store, manifest parser, signature verification, or runtime registry exists. All behavior is conceptual guidance inside Markdown only.
