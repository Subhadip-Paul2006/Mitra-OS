# Failure and Recovery

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document connector behavior when: internet unavailable, OAuth expires, refresh token revoked, API quota exhausted, MCP server crashes, browser session expires, Google Calendar sync error, local cache corrupted, connector disabled during execution, user disconnects account, scheduled sync overlaps manual sync, service changes API, write succeeds remotely but acknowledgment lost. Defines retries, idempotency, and user-visible status.

## Failure scenarios and recovery

| Failure | Detection | Recovery | User-visible status |
|---------|-----------|----------|---------------------|
| Internet unavailable | Network unreachable / timeout | Queue mutations; retry on restore | Offline |
| OAuth expired | 401 response | Refresh token; re-auth if refresh fails | Re-auth required |
| Refresh token revoked | 401 on refresh | Re-authentication required; clear cache | Account revoked |
| API quota exhausted | 429 / quota error | Rate-limited state; backoff; notify | Rate limited |
| MCP server crashes | Process exit / timeout | Restart server; fail pending invocations | Server error |
| Browser session expires | Session invalid | Surface re-auth to user | Session expired |
| Google Calendar sync error | Sync error response | Retry with backoff; preserve local state | Sync error |
| Local cache corrupted | Checksum / parse error | Re-sync from remote; local edits may be lost | Cache recovery |
| Connector disabled during execution | State change | Cancel in-flight operations | Connector disabled |
| User disconnects account | User action | Clear tokens; stop sync; clear cache | Disconnected |
| Scheduled sync overlaps manual sync | Concurrency detection | Serialize; manual wins or merge | Sync in progress |
| Service changes API | Schema mismatch / errors | Surface to user; manifest update needed | API changed |
| Write succeeds remotely, ack lost | Timeout after write | Idempotent retry; deduplicate by operation ID | Write pending |

## Retry and idempotency

- Transient failures: exponential backoff, bounded retries.
- Idempotent operations carry operation IDs; retries deduplicated.
- Non-idempotent writes (send email, create issue) require explicit user confirmation before retry.

## Failure recovery sequences

### MCP server crash

```mermaid
sequenceDiagram
    participant MC as MCP Client
    participant Server[MCP Server]
    participant CM[Connector Manager]
    participant Core[Mitra Core]

    MC->>Server: tool invocation
    Server-->>MC: process exited
    MC->>CM: server crashed
    CM->>Core: report connector error (isolated, Core unaffected)
    CM->>MC: restart server
    MC-->>CM: server restarted
    CM->>MC: fail pending invocations with error
    MC-->>CM: invocation failures reported
    CM-->>Core: recovery complete
```

### Google Calendar sync error

```mermaid
sequenceDiagram
    participant SE[Sync Engine]
    participant GCal[Google Calendar API]
    participant LS[Local Calendar Store]
    participant UI[Calendar UI]

    SE->>GCal: events.list (syncToken)
    GCal-->>SE: sync error
    SE->>SE: schedule retry with backoff
    SE->>LS: preserve local state
    SE-->>UI: sync error displayed
    UI-->>User: retry / dismiss
    note over SE: local events remain accessible offline
```

### Write succeeds remotely, acknowledgment lost

```mermaid
sequenceDiagram
    participant SE[Sync Engine]
    participant Remote[Remote Service]

    SE->>Remote: create record (operation ID = X)
    Remote->>Remote: record created
    Remote-->>SE: [acknowledgment lost / timeout]
    SE->>SE: retry with same operation ID X
    SE->>Remote: create record (operation ID = X)
    Remote->>Remote: duplicate detected, return existing
    Remote-->>SE: existing record (deduplicated)
    SE-->>SE: write confirmed idempotently
```

## Error classifications

| Class | Examples | Handling |
|-------|----------|----------|
| Transient | Network timeout, 5xx, 429 | Retry with backoff |
| Auth | 401, expired token | Refresh; re-auth if needed |
| Permission | 403, scope missing | Surface to user; no retry |
| Not found | 404 | Surface; do not retry |
| Rate limit | 429, quota | Backoff per provider |
| Permanent | Schema mismatch, API changed | Surface to user; manifest review |
| Isolation | Connector crash | Contain; Core unaffected |

## User-visible status

- Connector status displayed: online, syncing, offline, error, revoked, rate-limited, disconnected.
- Errors described in plain language; no raw stack traces.
- Retry/dismiss options offered where appropriate.
- Audit record kept of failures and recovery.

## Documentation-only boundary

No retry manager, error classifier, circuit breaker, or user-visible status UI exists. No failure recovery is implemented. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — error recovery manager, observability.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP server crash handling.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — token expiry and revocation.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — retry, backoff, tombstones.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — revocation enforcement.
