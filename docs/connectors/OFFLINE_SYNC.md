# Offline synchronization

## Proposed flow

```mermaid
sequenceDiagram
    actor Owner
    participant Local as Local store
    participant Outbox as Bounded outbox
    participant Gate as Permission gate
    participant Adapter as Mitra Connect
    participant Remote as External service
    Owner->>Local: Edit while offline
    Local->>Outbox: Persist mutation and idempotency key
    Note over Outbox: Wait for network and consent
    Outbox->>Gate: Recheck scope and destination
    alt authorized
        Gate-->>Outbox: Scoped receipt
        Outbox->>Adapter: Replay mutation
        Adapter->>Remote: Send bounded request
        Remote-->>Adapter: Version or conflict
        Adapter-->>Local: Commit result or present conflict
    else denied
        Gate-->>Outbox: Keep pending or cancel
    end
```

The outbox is durable and bounded. Every mutation has a stable idempotency key and causal/version metadata. Connector-specific conflict policy must be explicit; user edits cannot be silently discarded. Network failure retains pending work with capped backoff. Revoked permission prevents replay. No sync engine exists in the current workspace.

Acceptance requires crash/replay, duplicate, conflict, revoke, quota, timeout and offline tests. See [connector specification](CONNECTOR_SPECIFICATION.md), [data model](../architecture/DATA_AND_MEMORY_MODEL.md) and [permission model](../security/PERMISSION_MODEL.md).
