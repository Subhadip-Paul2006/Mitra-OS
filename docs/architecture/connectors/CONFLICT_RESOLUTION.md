# Conflict Resolution and Data Ownership

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design conflict resolution for calendar events, notes, tasks, connector metadata, and cached documents. Evaluate version identifiers, ETags, timestamps, source-specific revision tokens, optimistic concurrency, manual conflict resolution, and safe merge rules. Does not use last-write-wins blindly for consequential records. Defines which system is authoritative for each data category.

## Conflict categories

| Category | Authoritative system | Resolution approach |
|----------|---------------------|---------------------|
| Calendar events | Google Calendar (remote) for synced events; local for offline-only | Field-level merge; user resolution for consequential changes |
| Notes | Local file system | Last-write-wins with conflict file; surface concurrent edits |
| Tasks | Mitra Tasks (local) | Local authoritative; connector events propose, don't override |
| Connector metadata | Connector registry (local) | Local authoritative; remote metadata merged non-destructively |
| Cached documents | Source of truth (remote) | Re-fetch on conflict; local cache is a copy |

## Version identifiers

| Identifier | Use case | Reliability |
|------------|----------|-------------|
| ETag | HTTP resources (Drive, Gmail) | High when provided by server |
| Sync token | Google Calendar incremental sync | High for change detection |
| Timestamp | Local files, notes | Medium; clock skew risk |
| Revision token | Source-specific (GitHub, Slack) | High when provided |
| Operation ID | Offline mutation queue | High for idempotency |

## Conflict detection

- Compare local version vs remote version on sync.
- Use ETags, sync tokens, or revision tokens where available.
- Fall back to timestamps with clock-skew tolerance.
- Operation IDs prevent duplicate processing.

## Optimistic concurrency

- Writes carry expected version (ETag/revision).
- Server rejects stale writes with precondition failure.
- Client retries with fresh version or surfaces conflict.

## Safe merge rules

- Non-overlapping fields: merge automatically.
- Overlapping scalar fields: mark conflict; require user resolution.
- Overlapping structured fields (attendees, labels): union with deduplication; surface duplicates.
- Deletions (tombstones): deletion wins unless local edit is newer and user marks local authoritative.

## Manual conflict resolution

- Consequential records (calendar events, tasks with side effects) always surface to user.
- User chooses: local wins, remote wins, or manual edit.
- Resolution recorded in audit log.

## Last-write-wins prohibition

Last-write-wins is NOT used blindly for consequential records (calendar events, tasks, medical data). It is acceptable only for low-stakes data (cached metadata, preferences) where data loss is tolerable.

## Data ownership definition

| Data category | Owner | Can connector override? |
|---------------|-------|-------------------------|
| User-created local events | User (local) | No — only with explicit sync approval |
| Remote synced events | Remote source | Yes — via sync, with conflict resolution |
| Tasks/reminders | Mitra Tasks (local) | No — connectors propose only |
| Notes/files | User (local file system) | No |
| Connector metadata | Connector registry (local) | No — merged non-destructively |

## User-visible conflict reporting

- Conflicts listed in a conflict review UI.
- Each conflict shows: record type, local version, remote version, differing fields, suggested resolution.
- User must explicitly confirm resolution for consequential records.
- Audit record kept of each resolution.

## Documentation-only boundary

No conflict detector, merger, version store, or conflict review UI exists. All behavior is conceptual guidance inside Markdown only. No sync or merge operations are implemented.

## Cross-references

- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — sync engine and state machine.
- [GOOGLE_CALENDAR.md](GOOGLE_CALENDAR.md) — calendar conflict resolution decision tree.
- [CONNECTOR_EVENTS.md](CONNECTOR_EVENTS.md) — connector event integration.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — conflict check resource cost.
