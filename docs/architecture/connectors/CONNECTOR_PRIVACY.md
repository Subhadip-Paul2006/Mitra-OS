# Connector Privacy

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate connectors with Phase 04 memory: temporary connector results, persistent synchronized cache, user-approved long-term memory, sensitive information, restricted medical information, source provenance, retention, revocation, and deletion propagation. Connector access must not imply permission to retain all retrieved information indefinitely. Documents account-specific data isolation.

## Connector-to-memory lifecycle

```mermaid
sequenceDiagram
    participant Connector as Connector
    participant Cache[Offline Cache]
    participant Memory[Mitra Memory Phase 04]
    participant Restricted[Restricted Memory]
    participant User as User

    Connector->>Cache: store synchronized result (temporary)
    Cache-->>Connector: cached
    Connector->>Memory: propose long-term retention (user-approved)
    Memory-->>Connector: retention decision
    alt sensitive / medical
        Connector->>Restricted: store in restricted domain (explicit consent)
        Restricted-->>Connector: stored
    else general
        Connector->>Memory: store as user-approved memory
        Memory-->>Connector: stored
    end
    note over Cache: temporary results have TTL + retention policy
```

## Data classifications and memory domains

| Classification | Memory domain | Consent required? | Retention |
|----------------|---------------|-------------------|-----------|
| Public | General | No | Cache TTL |
| Internal | General | No | Cache TTL |
| Personal | General | Yes | User-approved |
| Sensitive | Restricted | Yes (explicit) | Limited; revocation clears |
| Medical | Restricted | Yes (explicit) | Clinical review boundary |
| Credential | Credential store | Yes (explicit) | Revocation clears |
| Restricted | Restricted (encrypted) | Yes (explicit) | Encrypted; DPAPI candidate |

## Temporary connector results

- Stored in offline cache with TTL.
- Not automatically promoted to long-term memory.
- Expired or evicted per cache freshness policy.

## Persistent synchronized cache

- Read-through cache with explicit freshness and retention.
- Sensitive data not retained indefinitely.
- Revocation triggers cache clearing.

## User-approved long-term memory

- Connector results enter long-term memory only with explicit user approval.
- Source provenance recorded (which connector, which account, when).
- User can review and delete retained connector data.

## Source provenance

- Every retained connector record stores: connector ID, account, source record ID, retrieval timestamp.
- Enables deletion propagation and source attribution.

## Retention

- Per-connector retention policy.
- Cache TTL default (configurable).
- Long-term memory retained until user deletes.
- Credentials cleared on revocation.

## Revocation and deletion propagation

- Revoking a connector clears its credentials and cache.
- Deleting user data propagates to cache and derived responses.
- Connector-specific data isolated per account.

## Account-specific data isolation

- Connector data separated by user, account, and permission scope.
- No cross-account data leakage.
- Account switching isolates credential and cache access.

## Documentation-only boundary

No memory integration, cache store, retention policy, or deletion propagation exists. No connector data is retained. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — memory boundaries.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — sensitive cache exposure control.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — cache freshness and retention.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — cache size profiles.
