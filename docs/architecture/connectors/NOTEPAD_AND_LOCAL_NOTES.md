# Notepad and Local Notes Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design integration with Windows Notepad and local text files: opening Notepad, creating/reading/updating notes, searching local notes, extracting candidate reminders, importing/exporting .txt and .md files, linking notes to scheduled tasks. Distinguishes Notepad as an editor, local files as storage, and SQLite as structured scheduler persistence — Notepad is not the authoritative scheduling database.

## Notepad and local notes architecture

```mermaid
flowchart TB
    subgraph UI [Mitra Shell]
        NotesUI[Notes UI]
    end

    subgraph NA [Notes Adapter]
        Notepad[Notepad Launcher]
        FS[File System Adapter]
        Watcher[File Change Monitor]
    end

    subgraph Store [Storage]
        LocalFiles[Local .txt/.md files]
        Scheduler["SQLite Scheduler (Phase 02/04)"]
    end

    NotesUI --> Notepad
    NotesUI --> FS
    FS --> LocalFiles
    Watcher --> LocalFiles
    FS --> Scheduler
    Scheduler -->|reminders only| NotesUI
```

## Supported capabilities

- Opening Notepad (process launch)
- Creating notes (local .txt/.md files)
- Reading authorized note files
- Updating note files
- Searching local notes
- Extracting candidate reminders (with explicit confirmation)
- Importing .txt and .md files
- Exporting notes
- Linking notes to scheduled tasks

## Design distinctions

| Concern | Role |
|---------|------|
| Notepad | Editor — launched as a process; not authoritative storage |
| Local files | Storage — .txt/.md files on disk |
| SQLite | Structured scheduler persistence — reminders/tasks only |

Notes are files; reminders derived from notes go into the scheduler, not back into Notepad as authoritative data.

## Evaluation

| Factor | Consideration |
|--------|---------------|
| Windows process launch | `std::process::Command` to launch `notepad.exe` |
| File system APIs | `std::fs` for read/write; `walkdir` for search |
| UI Automation | Only when justified; not default |
| File locking | Handle concurrent edits; atomic writes |
| Concurrent edits | Last-write-wins not blind; surface conflicts |
| Encoding | UTF-8 preferred; detect/validate encoding |
| File change monitoring | `notify` crate for file watchers |
| File permission boundaries | Respect Windows ACLs; read-only files not modified |

## Notes-to-reminder workflow

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Notes UI
    participant NA as Notes Adapter
    participant FS as File System
    participant Sched as Scheduler

    User->>UI: open note with deadline text
    UI->>NA: scan note for candidate reminders
    NA->>FS: read note file
    FS-->>NA: note content
    NA->>NA: extract candidate deadline/reminder
    NA-->>UI: candidate reminder proposed
    User->>UI: confirm reminder
    UI->>Sched: create scheduled task (explicit approval)
    Sched-->>UI: reminder scheduled
```

## File synchronization workflow

```mermaid
sequenceDiagram
    participant UI as Notes UI
    participant NA as Notes Adapter
    participant FS as File System
    participant Cloud[Cloud / connector cache]

    UI->>NA: import .txt/.md file
    NA->>FS: write local copy
    FS-->>NA: written
    alt sync enabled
        NA->>Cloud: upload note (explicit approval)
        Cloud-->>NA: uploaded
    end
    NA-->>UI: note imported
```

## Explicit confirmation requirement

Converting an ambiguous note into a scheduled action requires explicit user confirmation. Mitra never automatically creates tasks from note content without approval.

## Failure recovery

| Failure | Behavior |
|---------|----------|
| Notepad launch fails | Surface error; suggest alternative editor |
| File locked | Retry; inform user of locking process |
| Concurrent edit | Surface conflict; do not overwrite silently |
| Encoding invalid | Report encoding error; offer recovery options |
| File change missed | Polling fallback; re-scan on demand |

## Documentation-only boundary

No Notepad launcher, file system adapter, change monitor, notes-to-reminder pipeline, or scheduler integration exists. All behavior is conceptual guidance inside Markdown only. No process launch, no file access, no SQLite writes.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — native and file-based connector categories.
- [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) — shared sync engine.
- [CONNECTOR_EVENTS.md](CONNECTOR_EVENTS.md) — reminder/task event integration.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
