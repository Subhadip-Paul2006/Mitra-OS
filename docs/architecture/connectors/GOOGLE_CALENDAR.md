# Google Calendar Connector

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the Google Calendar connector: viewing calendars, listing/searching events, creating/editing/deleting events with authorization, recurring events, time zones, reminders, attendee visibility, calendar selection, multi-account handling, OAuth scopes, incremental synchronization, sync tokens, pagination, rate limits, quotas, failure recovery, and a native local calendar store for offline access.

Key distinction: Mitra's local calendar works offline. Google Calendar synchronization requires connectivity. A locally created event is not automatically present in Google Calendar until synchronization succeeds.

## Google Calendar connector architecture

```mermaid
flowchart TB
    subgraph UI [Mitra Shell]
        CalUI[Calendar UI]
    end

    subgraph GC [Google Calendar Connector]
        CalMgr[Calendar Manager]
        LocalStore[Local Calendar Store]
        Sync[Sync Engine]
        OAuth[OAuth Client]
    end

    subgraph Net [Network / Google]
        GCalAPI[Google Calendar API]
    end

    CalUI --> CalMgr
    CalMgr --> LocalStore
    CalMgr --> Sync
    Sync --> OAuth
    OAuth --> GCalAPI
    Sync --> GCalAPI
    LocalStore -->|offline read/write| CalMgr
```

## Supported capabilities

- Viewing calendars (calendar list)
- Listing events (time range, calendar selection)
- Searching events (free text, filters)
- Creating events (requires explicit authorization)
- Editing events (requires explicit authorization)
- Deleting events (requires explicit authorization)
- Recurring events (recurrence rules, exceptions)
- Time zones
- Event reminders
- Attendee visibility
- Calendar selection (primary / secondary)
- Multi-account handling (isolated per account)

## Google Calendar API research notes (to be verified)

| Item | Detail | Status |
|------|--------|--------|
| OAuth scopes | `https://www.googleapis.com/auth/calendar.readonly`, `.../calendar.events` | UNVERIFIED |
| Authentication | OAuth 2.0 + PKCE | UNVERIFIED |
| Incremental sync | syncToken / nextSyncToken | UNVERIFIED |
| Pagination | nextPageToken | UNVERIFIED |
| Event identifiers | event ID, recurring event ID + instance | UNVERIFIED |
| Recurrence exceptions | recurrence + exdate | UNVERIFIED |
| Deleted events | syncToken returns deleted entries | UNVERIFIED |
| Rate limits | per-project per-user quotas | UNVERIFIED |
| API quotas | quota units per operation | UNVERIFIED |

All provider claims above are UNVERIFIED against current Google Calendar API documentation.

## Offline event creation sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Calendar UI
    participant CM as Calendar Manager
    participant LS as Local Calendar Store
    participant SE as Sync Engine

    User->>UI: create event (offline)
    UI->>CM: create event request
    CM->>LS: write event (local, pending sync)
    LS-->>CM: event written locally
    CM->>SE: queue create mutation
    SE-->>CM: mutation queued
    CM-->>UI: event created (offline, pending sync)
    UI-->>User: event shown (local only)
    note over SE: syncs to Google Calendar when online
```

## Incremental sync workflow

```mermaid
sequenceDiagram
    participant SE as Sync Engine
    participant LS as Local Calendar Store
    participant OA as OAuth Client
    participant GCal as Google Calendar API

    SE->>LS: read last syncToken
    LS-->>SE: syncToken
    SE->>OA: access token
    OA-->>SE: token
    SE->>GCal: events.list (syncToken, maxResults)
    GCal-->>SE: events + newSyncToken + deleted entries
    SE->>LS: apply inserts/updates/deletes
    LS-->>SE: applied
    SE->>LS: store newSyncToken
    SE-->>SE: sync checkpoint complete
```

## Conflict resolution decision tree

```mermaid
flowchart TD
    Start[Conflict detected: local vs remote event changed]
    Src[Which source is authoritative?]
    LocalWin[Local wins: user explicitly edited offline]
    RemoteWin[Remote wins: Google Calendar is source of truth]
    Merge[Attempt field-level merge]
    Manual[Surface to user for manual resolution]
    Escalate[Consequential change: require explicit approval]

    Start --> Src
    Src -->|user marked local authoritative| LocalWin
    Src -->|consequential / write| Escalate
    Src -->|simple field conflict| Merge
    Merge -->|merge succeeds| LocalWin
    Merge -->|merge ambiguous| Manual
    Escalate --> Manual
```

## Recurring event update sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Calendar UI
    participant CM as Calendar Manager
    participant LS as Local Calendar Store
    participant SE as Sync Engine
    participant GCal as Google Calendar API

    User->>UI: edit recurring event (series or instance)
    UI->>CM: update recurrence + exdate
    CM->>LS: write updated series + instances
    LS-->>CM: written locally
    CM->>SE: queue update mutation (series ID + instance scope)
    SE->>GCal: events.patch (calendarId, eventId)
    GCal-->>SE: updated event
    SE->>LS: apply remote confirmation
    LS-->>SE: confirmed
    SE-->>CM: sync complete
    CM-->>UI: event updated
```

## Sync state transitions (calendar-specific)

| State | Meaning | Transition |
|-------|---------|------------|
| DISCONNECTED | No network / no auth | → AUTH_REQUIRED |
| AUTH_REQUIRED | OAuth needed | → ONLINE (after auth) |
| ONLINE | Connected, synced | → SYNCING |
| SYNCING | Incremental sync in progress | → ONLINE / OFFLINE / RATE_LIMITED |
| OFFLINE | Network lost | → ONLINE (restore) |
| PENDING_CHANGES | Local edits queued | → SYNCING |
| CONFLICT | Local vs remote conflict | → ONLINE (resolved) |
| RATE_LIMITED | Quota exhausted | → ONLINE (backoff complete) |
| ERROR | Unrecoverable error | → ONLINE / REVOKED |
| REVOKED | Credentials revoked | → AUTH_REQUIRED |

## Local calendar store

- Native local store for offline event access (not a Google Calendar clone).
- Stores events created/edited offline until sync succeeds.
- Separate from Google Calendar; local events are not automatically pushed.
- Conflict resolution applies on sync.

## Failure recovery

| Failure | Behavior |
|---------|----------|
| Internet unavailable | Offline event creation allowed; sync queued |
| OAuth expired | Refresh token used; re-auth if refresh fails |
| Refresh token revoked | Re-authentication required; cache cleared |
| API quota exhausted | Rate-limited state; backoff; user notified |
| Google Calendar sync error | Retry with backoff; preserve local state |
| Local cache corrupted | Re-sync from Google Calendar; local edits may be lost |
| Write succeeds remotely, ack lost | Idempotent retry using event ID; deduplicate |

## Documentation-only boundary

No Google Calendar API client, OAuth execution, local calendar store, sync engine, or calendar implementation exists. All behavior is conceptual guidance inside Markdown only. No live API calls, no account access, no real credentials.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth and credential storage.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — shared sync engine and state machine.
- [CONFLICT_RESOLUTION.md](CONFLICT_RESOLUTION.md) — conflict detection and resolution.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — Google Calendar API evaluation.
