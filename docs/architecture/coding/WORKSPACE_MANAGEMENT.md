# Workspace Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design workspace registration, root path authorization, and Windows-specific path isolation for Mitra Code. Workspace isolation must not assume that a string prefix check is sufficient. Windows path canonicalization and access-control requirements are defined.

## Workspace registration

| Field | Meaning |
|-------|---------|
| Workspace ID | Stable unique identifier |
| Root path | Canonicalized absolute path on Windows |
| Owner | User who registered the workspace |
| Trust level | Trusted / untrusted / unknown |
| Permissions | Allowed file types, command allowlist, network access |
| Created at | Registration timestamp |
| Last accessed | Last access timestamp |
| Expiration | Optional expiration |

## Root path authorization

- Root paths must be canonicalized before authorization.
- Windows drive letters resolved; UNC paths supported.
- Junction points and reparse points resolved before path comparison.
- Symlinks resolved; symlink targets outside workspace rejected.
- Case-insensitive paths normalized.
- Long paths supported (Windows `\\?\` prefix).
- File locking and ACLs respected.
- A string prefix check is NOT sufficient for workspace isolation.

## Path canonicalization rules

1. Resolve relative path to absolute.
2. Expand environment variables.
3. Resolve `.` and `..` segments.
4. Resolve Windows junction/reparse points.
5. Resolve symlinks recursively.
6. Normalize case (Windows case-insensitive).
7. Validate path is under registered root.
8. Reject path traversal (`..` escaping root).

## Workspace isolation requirements

- File mutation restricted to registered workspace root.
- Command execution working directory restricted to workspace.
- Git operations restricted to repositories under workspace.
- Network access scoped to workspace permissions.
- Protected paths: Windows system directories, user profile outside workspace, credential stores.

## Multi-repository projects

- Multiple repositories under one workspace supported.
- Nested repositories (git inside git) detected and flagged.
- Git worktrees supported; each worktree registered as a sub-path.
- Branch detection per repository.

## Dirty working trees

- Detected via `git status --porcelain`.
- User notified before edits if workspace is dirty.
- Uncommitted changes preserved during session.
- Edits do not silently overwrite user changes.

## Ignore rules

- `.gitignore` respected for file discovery.
- `.mitraignore` (proposed) for coding-specific exclusions.
- Generated files classified and excluded from analysis where configured.
- File classification: source, test, config, documentation, generated, binary.

## Security boundaries

- Workspace escape attacks prevented by canonicalization.
- Symlink attacks prevented by reparse resolution.
- ACL enforcement: operations fail if user lacks Windows ACL permissions.
- Protected paths never editable even within workspace.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [REPOSITORY_DISCOVERY.md](REPOSITORY_DISCOVERY.md) — repository detection.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing within workspace.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations within workspace.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No workspace registry exists. No root path authorization, path canonicalization, or workspace isolation is implemented. All concepts are proposed contracts inside Markdown only.
