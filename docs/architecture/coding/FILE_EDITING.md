# Controlled File Editing

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design controlled file editing operations for Mitra Code: read, create, replace, patch, rename, delete, multi-file transactions, encoding preservation, line-ending preservation, concurrent edit detection, dirty-file protection, atomic writes, and patch verification.

## Edit operations

| Operation | Description | Risk level |
|-----------|-------------|------------|
| Read | Read file contents | Level 0 |
| Create | Create new file | Level 1 |
| Replace | Replace entire file contents | Level 1–2 |
| Patch | Apply unified diff to file | Level 1–2 |
| Rename | Rename file within workspace | Level 1 |
| Delete | Delete file | Level 2 |

## Edit constraints

| Constraint | Specification |
|------------|---------------|
| Allowed workspace | Registered workspace root only |
| File type restrictions | Source, test, config, documentation (no binary) |
| Maximum file size | Per-profile limit (UNBENCHMARKED) |
| Maximum changed files | Per-profile limit (UNBENCHMARKED) |
| Protected paths | Windows system dirs, credential stores, secrets files |
| Symlink handling | Resolved; targets outside workspace rejected |
| Reparse-point handling | Resolved before path validation |
| Rollback metadata | Snapshot before every edit |

## Multi-file transactions

- Multiple file edits grouped into a single transaction.
- All edits in a transaction applied atomically where feasible.
- Transaction manifest records before/after state.
- Transaction can be rolled back as a unit.
- Partial failure leaves transaction in PARTIAL state.

## Encoding preservation

- File encoding detected before edit (UTF-8, UTF-16, ASCII, Latin-1).
- Encoding preserved after edit.
- BOM preserved if present.
- Invalid encoding: edit rejected with reason.

## Line-ending preservation

- Line endings detected (CRLF, LF, mixed).
- Line endings preserved after edit.
- Mixed line endings: user notified before edit.

## Concurrent edit detection

- File modification time checked before edit.
- If file changed since read, edit rejected.
- User prompted to reload and re-resolve.
- Prevents lost updates from concurrent editors.

## Dirty-file protection

- `git status --porcelain` checked before edit.
- If workspace has uncommitted changes, user notified.
- User can proceed with explicit confirmation.
- Uncommitted changes preserved during edits.

## Atomic writes

- Write to temporary file, then rename (where filesystem supports).
- On Windows: `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING`.
- Fallback: direct write with backup.
- Write verified by re-reading and comparing.

## Patch verification

- Patch applied to copy before original.
- Result validated (syntax check where parser available).
- Original preserved until verification passes.
- Failed patch: original unchanged, error reported.

## Protected paths

| Path pattern | Reason |
|--------------|--------|
| `C:\Windows\*` | System directory |
| `C:\Program Files\*` | Program files |
| `*\secrets\*` | Secret storage |
| `*\credentials\*` | Credential storage |
| `*.pem`, `*.key`, `*.p12` | Private keys |
| `.env` | Environment secrets |
| User profile outside workspace | Privacy |

## Editing sequence

```mermaid
sequenceDiagram
    participant Planner[Coding Task Planner]
    participant Permission[Tool Permission Gateway]
    participant Editor[File Editing Engine]
    participant Checkpoint[Checkpoint Manager]
    participant Filesystem[Filesystem]

    Planner->>Permission: request file edit
    Permission-->>Planner: edit approved within workspace
    Planner->>Checkpoint: create pre-edit snapshot
    Checkpoint-->>Planner: snapshot created
    Planner->>Editor: read file
    Editor->>Filesystem: read file contents
    Filesystem-->>Editor: file contents
    Editor->>Editor: apply edit in memory
    Editor->>Editor: verify encoding and line endings
    Editor->>Checkpoint: record edit manifest
    Editor->>Filesystem: write file (atomic)
    Filesystem-->>Editor: write confirmed
    Editor-->>Planner: edit complete
```

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [WORKSPACE_MANAGEMENT.md](WORKSPACE_MANAGEMENT.md) — workspace isolation.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — pre-edit snapshots.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff generation from edits.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No file editing engine exists. No read/create/replace/patch/rename/delete operations are implemented. No atomic writes, encoding preservation, or concurrent edit detection is implemented. All concepts are proposed contracts inside Markdown only.
