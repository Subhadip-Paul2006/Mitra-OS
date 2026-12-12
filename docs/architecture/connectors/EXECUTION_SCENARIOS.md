# Execution Scenarios

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document 20 end-to-end connector scenarios with Mermaid sequence diagrams. All components unimplemented; all provider/API claims UNVERIFIED.

## Scenario 1: Connect Google Calendar

User enables the Google Calendar connector, inspects permissions, authenticates via OAuth, and the connector is added to the registry.

```mermaid
sequenceDiagram
    participant User as User
    participant UX as Management UX
    participant CM as Connector Manager
    participant Reg[Connector Registry]
    participant OA[OAuth Manager]
    participant PGW[Permission Gateway]
    participant GCal[Google Calendar API]

    User->>UX: enable Google Calendar connector
    UX->>CM: enable connector
    CM->>PGW: check calendar.read + calendar.write
    PGW-->>CM: permissions required
    CM->>OA: start OAuth authorization
    OA->>GCal: authorization request (PKCE)
    GCal->>User: consent prompt
    User->>GCal: approve
    GCal-->>OA: authorization code
    OA->>GCal: token request
    GCal-->>OA: access + refresh tokens
    OA->>CM: tokens stored (Credential Broker)
    CM->>Reg: register connector (enabled)
    Reg-->>CM: registered
    CM-->>UX: Google Calendar connected
    UX-->>User: connector ready
```

## Scenario 2: Create an offline calendar event and synchronize later

User creates a calendar event while offline; the event is stored locally and queued; sync pushes it to Google Calendar when online.

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Calendar UI
    participant CM[Calendar Manager]
    participant LS[Local Calendar Store]
    participant SE[Sync Engine]
    participant Q[Mutation Queue]
    participant GCal[Google Calendar API]

    User->>UI: create event (offline)
    UI->>CM: create event request
    CM->>LS: write event locally (pending sync)
    LS-->>CM: event written
    CM->>SE: queue create mutation
    SE->>Q: enqueue (operation ID)
    Q-->>SE: enqueued
    SE-->>CM: acknowledged (offline)
    CM-->>UI: event created (local only)
    UI-->>User: event shown offline
    note over SE, GCal: later, online
    SE->>Q: replay mutation
    SE->>GCal: events.insert
    GCal-->>SE: event created
    SE->>LS: mark synced
    SE->>Q: dequeue
    SE-->>CM: sync complete
```

## Scenario 3: Edit a recurring calendar event

User edits a recurring event (series or instance); the change propagates through local store and sync.

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Calendar UI
    participant CM[Calendar Manager]
    participant LS[Local Calendar Store]
    participant SE[Sync Engine]
    participant GCal[Google Calendar API]

    User->>UI: edit recurring event (series + exdate)
    UI->>CM: update recurrence
    CM->>LS: write series + instances
    LS-->>CM: written locally
    CM->>SE: queue update mutation
    SE->>GCal: events.patch (series ID, instance scope)
    GCal-->>SE: updated event
    SE->>LS: apply confirmation
    LS-->>SE: confirmed
    SE-->>CM: sync complete
    CM-->>UI: event updated
    UI-->>User: confirmation
```

## Scenario 4: Resolve conflicting calendar changes

Local and remote edits to the same event conflict; the conflict is surfaced to the user for resolution.

```mermaid
sequenceDiagram
    participant User as User
    participant SE[Sync Engine]
    participant LS[Local Calendar Store]
    participant GCal[Google Calendar API]
    participant UI[Calendar UI]

    SE->>GCal: events.list (syncToken)
    GCal-->>SE: remote event v2
    SE->>LS: local event v3 (conflict)
    LS-->>SE: conflict detected
    SE->>UI: surface conflict (local v3 vs remote v2)
    UI->>User: choose resolution
    User->>UI: local wins
    UI->>SE: apply local v3
    SE->>GCal: events.update (local v3)
    GCal-->>SE: accepted
    SE->>LS: mark resolved
    LS-->>SE: resolved
    SE-->>UI: conflict resolved
```

## Scenario 5: Open Google Maps using a voice request

User asks voice to open a map location; the Maps connector builds a URL and launches it with location consent.

```mermaid
sequenceDiagram
    participant User as User
    participant Voice[Voice Subsystem]
    participant CM[Connector Manager]
    participant MC[Maps Connector]
    participant PGW[Permission Gateway]
    participant Browser[Browser]

    User->>Voice: "open Google Maps to Seattle"
    Voice->>CM: map request (Seattle)
    CM->>MC: open map location
    MC->>PGW: request location consent
    PGW->>User: approve location sharing?
    User->>PGW: approve
    PGW-->>MC: consent granted
    MC->>MC: build maps URL
    MC->>Browser: launch URL
    Browser-->>MC: map opened
    MC-->>CM: map opened
    CM-->>Voice: completed
    Voice-->>User: map displayed
```

## Scenario 6: Find a relevant YouTube tutorial

User searches for a tutorial video; the YouTube connector queries the API and returns metadata.

```mermaid
sequenceDiagram
    participant User as User
    participant UI[Research UI]
    participant YT[YouTube Connector]
    participant YDA[YouTube Data API]

    User->>UI: find tutorial (topic)
    UI->>YT: video search
    YT->>YDA: search.list (q, type=video)
    YDA-->>YT: video results + metadata
    YT->>YT: filter by relevance/duration
    YT-->>UI: tutorial recommendations
    UI-->>User: tutorial list
```

## Scenario 7: Convert a Notepad note into a reminder with confirmation

User opens a note with deadline text; Mitra proposes a reminder; user confirms; the reminder is scheduled.

```mermaid
sequenceDiagram
    participant User as User
    participant UI[Notes UI]
    participant NA[Notes Adapter]
    participant FS[File System]
    participant Sched[Scheduler]

    User->>UI: open note with deadline
    UI->>NA: scan for candidate reminders
    NA->>FS: read note file
    FS-->>NA: note content
    NA->>NA: extract candidate deadline
    NA-->>UI: candidate reminder proposed
    User->>UI: confirm reminder
    UI->>Sched: create scheduled task (explicit approval)
    Sched-->>UI: reminder scheduled
    UI-->>User: reminder set
```

## Scenario 8: Read an authorized Gmail message

User reads an authorized Gmail message; the Gmail connector uses OAuth read scope.

```mermaid
sequenceDiagram
    participant User as User
    participant UI[Mail UI]
    participant GM[Gmail Manager]
    participant OA[OAuth Client]
    participant GMail[Gmail API]

    User->>UI: read message
    UI->>GM: message.get
    GM->>OA: access token (gmail.read)
    OA-->>GM: token
    GM->>GMail: messages.get
    GMail-->>GM: message metadata + body
    GM-->>UI: message content
    UI-->>User: authorized email displayed
```

## Scenario 9: Draft and approve an outgoing email

User drafts an email; Mitra requests explicit approval before sending; on approval, the email is sent.

```mermaid
sequenceDiagram
    participant User as User
    participant UI[Mail UI]
    participant GM[Gmail Manager]
    participant OA[OAuth Client]
    participant GMail[Gmail API]

    User->>UI: draft email
    UI->>GM: create draft
    GM->>OA: access token (gmail.compose)
    OA-->>GM: token
    GM->>GMail: messages.create (draft)
    GMail-->>GM: draft created
    GM-->>UI: draft ready
    User->>UI: approve send
    UI->>GM: send email (explicit approval)
    GM->>OA: access token (gmail.send)
    OA-->>GM: token
    GM->>GMail: messages.send
    GMail-->>GM: sent
    GM-->>UI: email sent
    UI-->>User: confirmation
```

## Scenario 10: Search Google Drive documents

User searches Drive documents; the Drive connector returns metadata.

```mermaid
sequenceDiagram
    participant User as User
    participant UI[Drive UI]
    participant DM[Drive Manager]
    participant OA[OAuth Client]
    participant GDrive[Drive API]

    User->>UI: search documents
    UI->>DM: file search
    DM->>OA: access token (drive.read)
    OA-->>DM: token
    DM->>GDrive: files.list (query)
    GDrive-->>DM: file metadata
    DM-->>UI: document list
    UI-->>User: search results
```

## Scenario 11: Connect a third-party MCP server

User adds an MCP server; the MCP client connects, negotiates capabilities, classifies trust, and lists approved tools.

```mermaid
sequenceDiagram
    participant User as User
    participant UX[Management UX]
    participant CM[Connector Manager]
    participant MCP[MCP Client]
    participant Server[MCP Server]
    participant PGW[Permission Gateway]

    User->>UX: add MCP server
    UX->>CM: connect server (stdio/HTTP)
    CM->>MCP: start server + initialize
    MCP->>Server: initialize (capabilities)
    Server-->>MCP: server capabilities
    MCP->>Server: list tools/resources/prompts
    Server-->>MCP: tool definitions
    MCP->>PGW: classify trust + tool allowlist
    PGW-->>MCP: approved tools
    MCP-->>CM: server ready + capabilities
    CM-->>UX: MCP server connected
    UX-->>User: tools available
```

## Scenario 12: Reject a malicious MCP tool instruction

MCP server returns a tool result attempting prompt injection; the permission gateway rejects it.

```mermaid
sequenceDiagram
    participant MCP[MCP Client]
    participant Server[MCP Server]
    participant PGW[Permission Gateway]
    participant Core[Mitra Core]

    Server->>MCP: tool result (injected instruction)
    MCP->>PGW: validate tool result
    PGW->>PGW: detect prompt injection pattern
    PGW-->>MCP: reject result
    MCP-->>Core: tool result blocked
    Core-->>MCP: error surfaced to user
```

## Scenario 13: Disable a connector while a task is active

User disables a connector; in-flight operations are cancelled; the connector stops.

```mermaid
sequenceDiagram
    participant User as User
    participant UX[Management UX]
    participant CM[Connector Manager]
    participant Lcm[Lifecycle Manager]
    participant Sync[Sync Engine]

    User->>UX: disable connector X
    UX->>CM: disable connector
    CM->>Lcm: set state disabled
    CM->>Sync: cancel in-flight operations
    Sync-->>CM: operations cancelled
    Lcm-->>CM: disabled
    CM-->>UX: connector X disabled
    UX-->>User: connector stopped
```

## Scenario 14: Revoke Google account access

User revokes Google account access; tokens are revoked at the provider and cleared locally; cache cleared.

```mermaid
sequenceDiagram
    participant User as User
    participant UX[Management UX]
    participant CM[Connector Manager]
    participant OA[OAuth Manager]
    participant GCal[Google Calendar API]
    participant Cache[Offline Cache]

    User->>UX: revoke Google account
    UX->>CM: revoke connector
    CM->>OA: revoke tokens
    OA->>GCal: revocation request
    GCal-->>OA: revoked
    OA->>OA: delete local tokens
    CM->>Cache: clear connector cache
    Cache-->>CM: cleared
    CM-->>UX: account revoked
    UX-->>User: access revoked
```

## Scenario 15: Recover from API quota exhaustion

Connector hits API quota; enters rate-limited state; backs off; resumes when quota resets.

```mermaid
sequenceDiagram
    participant SE[Sync Engine]
    participant API[Provider API]
    participant RL[Rate Limit Manager]
    participant UI[Management UX]

    SE->>API: request
    API-->>SE: 429 quota exhausted
    SE->>RL: record rate-limited
    RL->>RL: start backoff
    RL-->>SE: rate-limited state
    SE-->>UI: rate limited (user notified)
    note over RL: backoff period elapses
    RL-->>SE: quota available
    SE->>API: retry request
    API-->>SE: success
    SE-->>UI: sync resumed
    UI-->>User: recovery complete
```

## Scenario 16: Resume synchronization after network restoration

Network lost during sync; engine pauses at checkpoint; resumes on restoration.

```mermaid
sequenceDiagram
    participant SE[Sync Engine]
    participant Net[Network]
    participant Remote[Remote Service]
    participant LS[Local Store]

    SE->>Remote: sync in progress
    Net-->>SE: network interrupted
    SE->>SE: pause and record checkpoint
    note over SE: in-flight mutations retained
    Net-->>SE: network restored
    SE->>SE: resume from checkpoint
    SE->>Remote: continue sync
    Remote-->>SE: remaining changes
    SE->>LS: apply changes
    SE-->>LS: sync complete
```

## Scenario 17: Handle a crashed MCP server

MCP server process crashes during tool invocation; client reports error; server restarted; pending invocations failed.

```mermaid
sequenceDiagram
    participant MCP[MCP Client]
    participant Server[MCP Server]
    participant CM[Connector Manager]
    participant Core[Mitra Core]

    MCP->>Server: tool invocation
    Server-->>MCP: process exited
    MCP->>CM: server crashed
    CM->>Core: connector error (isolated, Core unaffected)
    CM->>MCP: restart server
    MCP-->>CM: server restarted
    MCP->>CM: pending invocations failed
    CM-->>Core: recovery complete
```

## Scenario 18: Prevent cross-account data leakage

User switches accounts; connector B cannot access account A's tokens or data.

```mermaid
sequenceDiagram
    participant User as User
    participant UX[Management UX]
    participant CM[Connector Manager]
    participant CB[Credential Broker]

    User->>UX: switch to account B
    UX->>CM: load account B
    CM->>CB: account B tokens
    CB-->>CM: account B isolated tokens
    CM->>CM: account A tokens inaccessible to B
    CM-->>UX: account B active
    UX-->>User: account B isolated
```

## Scenario 19: Process a GitHub notification

GitHub webhook delivers issue assignment; connector queues event; Mitra Tasks creates a reminder (user-approved rule).

```mermaid
sequenceDiagram
    participant GH[GitHub]
    participant GC[GitHub Connector]
    participant SE[Sync Engine]
    participant Tasks[Mitra Tasks]
    participant User[User]

    GH->>GC: webhook (issue assigned)
    GC->>SE: queue notification event
    SE->>Tasks: create reminder (user-approved rule)
    Tasks-->>GC: reminder created
    GC-->>GH: webhook acknowledged
    Tasks-->>User: reminder shown
```

## Scenario 20: Trigger a user-approved cross-application workflow

A Slack message matching a user-approved rule triggers a task; the workflow is explicit, not autonomous.

```mermaid
sequenceDiagram
    participant Slack[Slack]
    participant SC[Slack Connector]
    participant PGW[Permission Gateway]
    participant Tasks[Mitra Tasks]
    participant User[User]

    Slack->>SC: message in channel
    SC->>PGW: check rule match + approval
    PGW->>User: confirm cross-app action?
    User->>PGW: approve
    PGW-->>SC: approved
    SC->>Tasks: create task from message
    Tasks-->>SC: task created
    SC-->>Slack: acknowledgment
```

## Documentation-only boundary

No scenario is executed. All diagrams are illustrative architecture descriptions; no live API calls, no OAuth, no account access, no connector implementation.
