# Git Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design Git integration for status inspection, branch detection, diff inspection, commit history, staging, commit preparation, branch creation, worktree creation, conflict detection, merge preparation, and pull request preparation. Separate permissions for each Git operation level.

## Git operations and permissions

| Operation | Permission level | Description |
|-----------|-----------------|-------------|
| Git status inspection | Read | Read-only metadata |
| Branch detection | Read | Read-only metadata |
| Diff inspection | Read | Read-only diff viewing |
| Commit history | Read | Read-only history |
| Staging | Write | Stage changes for commit |
| Commit preparation | Write | Create commit object |
| Branch creation | Write | Create new branch |
| Worktree creation | Write | Create worktree |
| Conflict detection | Read | Detect merge conflicts |
| Merge preparation | Write | Prepare merge |
| Pull request preparation | Write + Network | Prepare PR for external hosting |
| Push | Write + Network | Push to remote |
| Merge | Write + Network | Merge branches |
| Reset | Destructive | Requires explicit confirmation |
| Rebase | Destructive | Requires explicit confirmation |
| Delete branches | Destructive | Requires explicit confirmation |

## Permission separation

- Reading Git metadata requires no approval.
- Modifying working tree requires workspace write permission.
- Staging requires explicit user approval.
- Committing requires explicit user approval with reviewed diff.
- Pushing requires fresh explicit confirmation.
- Opening pull requests requires fresh explicit confirmation.
- Merging requires explicit confirmation.
- Destructive operations (reset, rebase, delete) require explicit confirmation.

## No automatic operations

- No automatic push or merge without authorization.
- No silent discard of uncommitted changes.
- No automatic branch creation without user approval.
- No automatic worktree creation without user approval.

## Git lifecycle

```mermaid
stateDiagram-v2
    [*] --> Clean : working tree clean
    Clean --> Modified : file edited
    Modified --> Staged : changes staged
    Staged --> Committed : commit created
    Committed --> Clean : on branch
    Modified --> BranchCreated : new branch created
    BranchCreated --> WorktreeCreated : worktree created
    WorktreeCreated --> MergePrepared : merge prepared
    MergePrepared --> PushPrepared : push prepared
    PushPrepared --> [*] : pushed to remote
    Committed --> ConflictDetected : merge conflict
    ConflictDetected --> Modified : conflict resolved
    Modified --> [*] : user cancels
```

## Branch detection

- Current branch via `git branch --show-current`.
- Local branches via `git branch`.
- Remote branches via `git branch -r`.
- HEAD state detected (detached, merging, rebasing).
- Branch names validated for safe characters.

## Worktree management

- `git worktree list` used to discover worktrees.
- Each worktree treated as a separate checkout.
- Worktree paths canonicalized for workspace isolation.
- Worktree creation requires workspace write permission.

## Conflict detection

- `git merge --no-commit --no-ff` used to detect conflicts without applying.
- Conflicts reported per file.
- User must resolve conflicts before proceeding.
- Automatic conflict resolution not performed.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff review before commit.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — Git-aware checkpoints.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No Git integration manager exists. No Git operations are implemented. No commit, push, branch, worktree, or merge functionality exists. All concepts are proposed contracts inside Markdown only.
