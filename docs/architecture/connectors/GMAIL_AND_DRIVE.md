# Gmail and Google Drive Connectors

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design Gmail (read/search/metadata/draft/send/labels/attachments) and Google Drive (search/files/metadata/read/upload/folders/export/sharing) connectors. Research current API scopes, quotas and restrictions. Separate read-only operations from write operations. Treat email attachments and external documents as untrusted content. Document offline cache limitations and sensitive-data retention.

## Gmail capabilities

- Read authorized email
- Search email
- Retrieve message metadata
- Draft email
- Send email with explicit authorization
- Manage labels where permitted
- Process attachments safely

## Google Drive capabilities

- Search files
- Retrieve metadata
- Read authorized documents
- Upload files
- Create folders
- Export supported document formats
- Manage sharing with explicit approval

## Gmail and Drive architecture

```mermaid
flowchart TB
    subgraph UI [Mitra Shell]
        MailUI[Mail UI]
        DriveUI[Drive UI]
    end

    subgraph GC [Gmail Connector]
        GmailMgr[Gmail Manager]
    end

    subgraph DC [Drive Connector]
        DriveMgr[Drive Manager]
    end

    subgraph OA [OAuth]
        OAuth[OAuth Client]
        Store[Credential Store]
    end

    MailUI --> GmailMgr
    DriveUI --> DriveMgr
    GmailMgr --> OAuth
    DriveMgr --> OAuth
    OAuth --> Store
```

## Gmail authorization and execution sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Mail UI
    participant GM as Gmail Manager
    participant OA as OAuth Client
    participant GA[Gmail API]

    User->>UI: read authorized email
    UI->>GM: message list request
    GM->>OA: access token (gmail.read scope)
    OA-->>GM: token
    GM->>GA: messages.list
    GA-->>GM: message metadata
    GM-->>UI: message list
    UI-->>User: authorized email

    User->>UI: send email
    UI->>GM: draft + send request
    GM->>OA: access token (gmail.send scope)
    OA-->>GM: token
    GM->>GA: messages.send
    GA-->>GM: sent confirmation
    GM-->>UI: email sent (explicitly authorized)
    UI-->>User: confirmation
```

## Google Drive authorization and execution sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Drive UI
    participant DM as Drive Manager
    participant OA as OAuth Client
    participant DA[Drive API]

    User->>UI: search documents
    UI->>DM: file search request
    DM->>OA: access token (drive.read scope)
    OA-->>DM: token
    DM->>DA: files.list (query)
    DA-->>DM: file metadata
    DM-->>UI: document list
    UI-->>User: search results

    User->>UI: upload file
    UI->>DM: upload request (explicit approval)
    DM->>OA: access token (drive.write scope)
    OA-->>DM: token
    DM->>DA: files.create (upload)
    DA-->>DM: file created
    DM-->>UI: upload complete
    UI-->>User: confirmation
```

## Read vs write separation

| Operation | Gmail scope example | Drive scope example | Approval |
|-----------|---------------------|---------------------|----------|
| Read messages/files | `gmail.read` | `drive.read` | No (already authorized) |
| Search | `gmail.read` | `drive.read` | No |
| Metadata | `gmail.read` | `drive.read` | No |
| Draft email | `gmail.compose` | n/a | Yes |
| Send email | `gmail.send` | n/a | Explicit |
| Upload file | n/a | `drive.write` | Explicit |
| Create folder | n/a | `drive.write` | Explicit |
| Manage sharing | n/a | `drive.write` | Explicit |
| Delete | `gmail.modify` | `drive.write` | Explicit |

Scope names above are illustrative placeholders; actual provider scope strings must be verified against current provider documentation.

## Attachment and external document safety

- Email attachments treated as untrusted content; scanned before opening.
- External documents from Drive treated as untrusted; no automatic execution.
- Attachments not stored in general memory without explicit consent.
- Sensitive attachments route to restricted memory (Phase 04) if retained.

## Offline cache limitations

- Gmail: message metadata cached read-only; send/draft requires online.
- Drive: file metadata cached; document content cached read-only with TTL; upload requires online.
- Offline cache has explicit freshness and retention policies; sensitive data not retained indefinitely.

## Sensitive-data retention

- Sensitive email content and documents do not automatically enter general memory.
- User-approved retention only; restricted memory for medical/credential data.
- Revocation triggers cache clearing per connector revocation behavior.

## Failure recovery

| Failure | Behavior |
|---------|----------|
| OAuth expired | Refresh token; re-auth if refresh fails |
| API quota exhausted | Rate-limited state; backoff; user notified |
| Send fails | Retry with idempotency; surface failure to user |
| Upload fails | Resumable upload where supported; retry |
| Network lost | Offline cache usable for reads; writes queued |

## Documentation-only boundary

No Gmail/Drive API client, OAuth execution, attachment scanner, cache, or upload implementation exists. No live API calls, no account access, no email sent, no files uploaded. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — REST API category.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth and credential storage.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — attachment safety and untrusted content.
- [CONNECTOR_PRIVACY.md](CONNECTOR_PRIVACY.md) — sensitive-data retention and restricted memory.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — offline cache.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — Gmail and Drive API evaluation.
