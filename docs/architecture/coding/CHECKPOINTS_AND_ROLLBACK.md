# Checkpoints and Rollback

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design checkpoints and rollback for pre-edit snapshots, change manifests, Git-aware checkpoints, file-level rollback, session recovery, partial rollback, conflict handling, and recovery after process crash. Rollback of local files distinguished from irreversible remote actions.

## Pre-edit snapshots

| Aspect | Specification |
|--------|---------------|
| Timing | Before every file edit |
| Storage | SQLite via Phase 04 memory architecture |
| Contents | File contents, modification time, permissions |
| Verification | Checksum before and after edit |
| Retention | Per session; cleaned on session completion |

## Change manifests

| Field | Meaning |
|-------|---------|
| Manifest ID | Stable unique identifier |
| Session ID | Associated coding session |
| Timestamp | Manifest creation time |
| Files changed | List of file paths |
| Before state | Checksums before edits |
| After state | Checksums after edits |
| Rollback possible | Boolean |

## Git-aware checkpoints

- Checkpoint created before each Git operation.
- Checkpoint includes `git status --porcelain` output.
- Checkpoint includes current branch and HEAD.
- Checkpoint linked to session record.
- Checkpoint can restore working tree to exact state.

## File-level rollback

- Individual files restored to checkpoint state.
- Rollback verified by checksum comparison.
- Rollback does not affect unrelated files.
- Rollback recorded in audit log.

## Session recovery

| Session state at crash | Recovery action |
|------------------------|-----------------|
| EXECUTING | Restore to last checkpoint; mark FAILED or READY |
| VALIDATING | Re-run validation or mark PARTIAL |
| REPAIRING | Resume repair loop if budget remains |
| REVIEWING | Remain in REVIEWING; resumable by user |
| READY | Remain READY; re-admitted on restart |

## Partial rollback

- Rollback to specific checkpoint within session.
- Files changed after checkpoint restored to checkpoint state.
- Files unchanged since checkpoint left untouched.
- Partial rollback recorded in audit log.

## Conflict handling

- Concurrent modification detected via file mtime.
- User prompted to resolve conflict.
- Conflict resolution: accept theirs, accept ours, or manual merge.
- Conflict resolution recorded in audit log.

## Recovery after process crash

- Session state recovered from SQLite.
- Last checkpoint applied.
- In-flight edits discarded (not applied).
- User notified of recovered state.

## Rollback vs irreversible actions

| Action type | Rollback possible |
|-------------|-------------------|
| Local file edits | Yes (via checkpoint) |
| Git commit (local) | Yes (via `git reset`) |
| Git push (remote) | No (requires revert commit) |
| Pull request creation | No (requires PR close) |
| External network call | No (requires compensation) |
| File deletion | Yes (via checkpoint) |

Destructive Git reset is NOT the default recovery mechanism. Checkpoint-based rollback preferred.

## Recovery sequence

```mermaid
sequenceDiagram
    participant User as User
    participant SM[Coding Session Manager]
    participant Checkpoint[Checkpoint Manager]
    participant Editor[File Editing Engine]
    participant Git[Git Integration Manager]

    User->>SM: resume session after crash
    SM->>Checkpoint: load last checkpoint
    Checkpoint-->>SM: checkpoint state
    SM->>Editor: restore files to checkpoint
    Editor->>Editor: verify checksums
    Editor-->>SM: files restored
    SM->>Git: verify Git state matches checkpoint
    Git-->>SM: Git state verified
    SM-->>User: session recovered; ready to resume
```

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations.
- [FILE_EDITING.md](FILE_EDITING.md) — pre-edit snapshots.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states.

## Documentation-only boundary

No checkpoint manager exists. No pre-edit snapshots, change manifests, Git-aware checkpoints, or rollback functionality is implemented. All concepts are proposed contracts inside Markdown only.
