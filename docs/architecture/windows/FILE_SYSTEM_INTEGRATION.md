# File System and Explorer Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design file system and Explorer integration for Mitra System on Windows. Cover file discovery, file opening, directory navigation, search, copy/move, rename, delete, Recycle Bin operations, file metadata, change monitoring, and Explorer integration.

Address NTFS permissions, reparse points, symlinks, UNC paths, long paths, locked files, file ownership, protected folders, and OneDrive synchronization conflicts. Destructive operations require appropriate confirmation. Define rollback and recovery limitations.

## File operations

| Operation | Permission | Approval | Rollback |
|-----------|-----------|----------|----------|
| Read file | workspace:read | Auto (Level 0-1) | N/A |
| Open file | workspace:read | Auto (Level 0-1) | N/A |
| List directory | workspace:read | Auto (Level 0-1) | N/A |
| Search files | workspace:read | Auto (Level 0-1) | N/A |
| Create file | workspace:write | Interactive | Checkpoint |
| Copy file | workspace:write | Interactive | Checkpoint |
| Move file | workspace:write | Interactive | Checkpoint |
| Rename file | workspace:write | Interactive | Checkpoint |
| Delete file | workspace:destroy | Interactive + confirmation | Recycle Bin |
| Recycle Bin restore | workspace:write | Interactive | Checkpoint |
| File metadata | workspace:read | Auto (Level 0-1) | N/A |
| Change monitoring | workspace:read | Auto | N/A |

## NTFS permissions

1. Check file access rights before any operation via Windows ACL.
2. Respect read-only, hidden, and system file attributes.
3. Report access denied without attempting privilege escalation.
4. Do not modify ACLs without explicit user authorization.
5. Inherited permissions respected; effective access computed before operation.

## Reparse points and symlinks

1. Resolve reparse points and symlinks before any file access.
2. Canonicalize paths using Windows path canonicalization (GetFullPathNameW).
3. Verify canonical path is within authorized workspace root.
4. Reject access to symlink targets outside workspace.
5. Report symlink/reparse-point attacks as security events.

## UNC paths

1. UNC paths (\\server\share) allowed only within authorized workspace.
2. Network credentials not stored; use current user context.
3. Offline files and slow network handled gracefully with timeouts.
4. Report network unavailability rather than failing silently.

## Long paths

1. Support long paths (>260 chars) via Windows long-path prefix (\\?\).
2. Enable long-path awareness in process manifest where applicable.
3. Report path length limitations gracefully.

## Locked files

1. Detect file locks via CreateFile with exclusive access attempt.
2. Report locked file with reason; do not force unlock.
3. Suggest retry after releasing application.
4. No forced file access that could corrupt data.

## File ownership

1. Verify file owner before write/delete operations.
2. Cross-user file access denied by default.
3. System files (Windows, Program Files) read-only for standard users.
4. Ownership verified via Windows security APIs.

## Protected folders

1. Protected folders (Windows, Program Files, System32, etc.) read-only for standard users.
2. Write/delete in protected folders requires administrator approval.
3. No automatic elevation; UAC boundary respected.
4. Report protection rather than attempting bypass.

## OneDrive synchronization conflicts

1. Detect OneDrive sync status via Windows API where available.
2. Avoid operations on files actively syncing.
3. Report sync conflicts rather than overwriting.
4. User resolves OneDrive conflicts manually.

## Recycle Bin operations

1. Delete moves file to Recycle Bin (SHFileOperation with FOF_ALLOWUNDO).
2. Restore from Recycle Bin requires interactive approval.
3. Permanent delete requires stronger confirmation (separate approval).
4. Recycle Bin operations are best-effort; not all drives support Recycle Bin.

## Explorer integration

1. Explorer context menu integration only with explicit user installation.
2. No automatic shell extension registration.
3. Explorer integration respects Windows shell security boundaries.
4. Uninstall removes all shell extensions cleanly.

## Change monitoring

1. Use ReadDirectoryChangesW for bounded directory watch.
2. Debounce events to avoid notification storms.
3. Respect resource budgets; limit concurrent watches.
4. Events published to System Event Router with deduplication.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI boundaries.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — action risk levels.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — file change events.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — file path privacy.
- [AGENTS.md](../../../../AGENTS.md) — cancellation invariants.

## Documentation-only boundary

No file system adapter, file operation, or Explorer integration exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.