# Connector Management UX

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design future user workflows for connector management: browse connectors, inspect permissions, enable, authenticate, test connection, view status, review data access, change scopes, pause synchronization, disconnect, revoke credentials, delete local cache, uninstall connector. Distinguishes disabling, disconnecting, revoking, and deleting.

## Connector onboarding journey

```mermaid
sequenceDiagram
    participant User as User
    participant UX as Management UX
    participant CM as Connector Manager
    participant Reg[Connector Registry]
    participant OA[OAuth Manager]
    participant PGW[Permission Gateway]

    User->>UX: browse connectors
    UX->>CM: list available connectors
    CM->>Reg: query manifests
    Reg-->>CM: connector catalog
    CM-->>UX: catalog + capabilities
    UX-->>User: connector list
    User->>UX: enable connector X (inspect permissions)
    UX->>CM: enable connector X
    CM->>PGW: check required permissions
    PGW-->>CM: permissions required
    CM->>OA: initiate OAuth
    OA-->>CM: authorization started
    User->>OA: approve authorization
    OA-->>CM: account connected
    CM->>CM: test connection
    CM-->>UX: connector X enabled
    UX-->>User: connector X ready
```

## Connector removal journey

```mermaid
sequenceDiagram
    participant User as User
    participant UX as Management UX
    participant CM as Connector Manager
    participant Reg[Connector Registry]
    participant OA[OAuth Manager]
    participant Cache[Offline Cache]

    User->>UX: manage connector X
    UX->>CM: connector status
    CM-->>UX: status + data access
    alt disable
        User->>UX: disable connector
        UX->>CM: disable connector X
        CM->>CM: stop sync + events
        CM-->>UX: disabled
    end
    alt disconnect
        User->>UX: disconnect account
        UX->>CM: disconnect connector X
        CM->>OA: clear tokens
        CM->>CM: stop future access
        CM-->>UX: disconnected
    end
    alt revoke
        User->>UX: revoke credentials
        UX->>CM: revoke connector X
        CM->>OA: revoke at provider + delete local
        CM->>Cache: clear cache
        CM-->>UX: revoked
    end
    alt delete / uninstall
        User->>UX: uninstall connector
        UX->>CM: uninstall connector X
        CM->>OA: delete credentials
        CM->>Cache: delete local cache
        CM->>Reg: remove registry entry
        CM-->>UX: uninstalled
    end
    UX-->>User: connector X removed
```

## Distinguishing disable / disconnect / revoke / delete

| Action | Effect | Reversible | Credentials | Cache | Future access |
|--------|--------|------------|-------------|-------|---------------|
| Disable | Connector inactive | Yes (re-enable) | Retained | Retained | Stopped |
| Disconnect | Account disconnected | Yes (reconnect) | Cleared | Retained | Stopped |
| Revoke | Provider credentials revoked | Yes (re-auth) | Deleted | Cleared | Stopped |
| Delete / uninstall | Connector removed | No (re-install) | Deleted | Deleted | Stopped |

## Management workflows

| Workflow | Steps |
|----------|-------|
| Browse connectors | List catalog with capabilities, trust level, state |
| Inspect permissions | Show required permissions per connector |
| Enable connector | Install + request permissions + OAuth |
| Authenticate | OAuth flow; user approves at provider |
| Test connection | Verify API access; report health |
| View connector status | Online/syncing/offline/error/revoked state |
| Review data access | Show what data connector can read/write |
| Change scopes | Modify permissions; re-consent if expanded |
| Pause synchronization | Temporarily halt sync; queue mutations |
| Disconnect | Clear tokens; stop future access; retain cache |
| Revoke credentials | Revoke at provider; delete local tokens + cache |
| Delete local cache | Clear cached data without removing connector |
| Uninstall connector | Remove registry entry, credentials, cache |

## User-approved rule management

- Cross-application automation rules listed with trigger, action, approval status.
- User can enable/disable/delete rules.
- Rule changes require re-approval for new actions.

## Documentation-only boundary

No management UI, onboarding flow, removal flow, or rule management exists. No connector state changes are performed. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — connector lifecycle manager.
- [CONNECTOR_REGISTRY.md](CONNECTOR_REGISTRY.md) — registry states (enabled/disabled/disconnected/revoked).
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth and credential storage.
- [CONNECTOR_EVENTS.md](CONNECTOR_EVENTS.md) — user-approved rule management.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — pause synchronization impact.
