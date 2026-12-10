# Connector specification

Future Mitra Connect adapters declare id, version, capabilities, authentication, scopes, network/offline behavior, resource budget and lifecycle. The independent permission gate checks every consequential operation. Revocation, expiry, cancellation and isolated failure are required. Candidate metadata is in [the registry](../../registry/connectors.toml); free-tier claims remain UNVERIFIED.

```mermaid
classDiagram
    class ConnectorDescriptor {
      +id
      +version
      +capabilities
      +required_scopes
      +offline_mode
    }
    class ConnectorSession {
      +authorize()
      +execute()
      +cancel()
      +revoke()
    }
    class PermissionGate {
      +check(capability, target)
    }
    ConnectorDescriptor --> ConnectorSession : configures
    ConnectorSession --> PermissionGate : requests decision
```

The class view is a conceptual contract, not Rust code or a finalized API. An adapter cannot grant its own permission. Offline mutation and conflict policy are specified in [offline sync](OFFLINE_SYNC.md); MCP servers are untrusted adapters under [MCP architecture](MCP_ARCHITECTURE.md). Acceptance requires scoped OAuth/secret storage, denial, revoke, expiry, timeout, bounded result and 4 GB resource tests before adoption.
