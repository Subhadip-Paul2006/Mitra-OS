# Connector Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate with Phase 06 connector architecture. Connector-triggered workflows run through the Trigger Engine; connector actions require the Permission Gateway.

## Supported connectors (documented in Phase 06)

Google Calendar, Gmail, Google Drive, GitHub, Slack, Telegram, local notes, file system, MCP tools, browser connectors. All are proposed and UNIMPLEMENTED.

## Connector permission checks

| Check | Description |
|-------|-------------|
| Credential availability | User has granted connector credentials |
| Rate-limit admission | Connector rate budget enforced before the call |
| Connector health | Unhealthy connectors fail fast; no silent retry loops |
| Event deduplication | Duplicate connector events are suppressed |
| External action verification | Connector writes rechecked at execution time |
| Revocation propagation | Revoked credentials immediately disable related triggers |

## Connector-triggered workflow

```mermaid
sequenceDiagram
    participant User as User
    participant Connect[Mitra Connect]
    participant TE[Trigger Engine]
    participant PGW[Permission Gateway]
    participant Connector[Connector]

    Connector->>Connect: event received
    Connect->>TE: admit trigger event
    TE->>TE: validate user authorization
    TE->>PGW: check permissive scope for action
    alt authorized
        PGW-->>TE: approved
        TE->>TE: schedule task
    else not authorized
        PGW-->>TE: denied
        TE-->>User: trigger discarded
    end
```

## Cross-references

- [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger admission.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval for connector writes.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — connector credential threats.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — connector budget.