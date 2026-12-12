# Mitra Code Implementation Contract

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by this document. All interfaces are illustrative sketches inside Markdown only.

## Purpose

Define proposed module boundaries and illustrative Rust traits for the Mitra Code subsystem (Phase 09). This contract is a design reference for future implementation only. No code is compiled or executed.

## Module boundaries

### Mitra Core

| Module | Responsibility |
|--------|---------------|
| Coding Request Gateway | Entry point for coding requests; validation and routing |
| Coding Session Manager | Session lifecycle, persistence, restart recovery |
| Workspace Registry | Workspace registration, root path authorization, isolation |
| Repository Discovery Engine | Repository detection, branches, worktrees, dirty state |
| Tool Permission Gateway | Non-LLM permission gate for edits, commands, Git |
| File Editing Engine | Controlled read/create/replace/patch/rename/delete |
| Patch Manager | Diff generation, patch verification, atomic application |
| Diff Reviewer | Semantic summaries, risk classification, sensitive-file detection |
| Test and Build Coordinator | Build/test coordination through controlled command runner |
| Controlled Command Runner | Process isolation, allowlists, timeouts, resource limits |
| Git Integration Manager | Git status, branch, diff, commit prep, worktree management |
| Recovery Manager | Crash recovery, partial rollback, conflict handling |
| Audit and Observability Manager | Audit events and coding metrics |

### Mitra Brain

| Module | Responsibility |
|--------|---------------|
| Repository Intelligence Adapter | Graphify graph adaptation for code navigation |
| Symbol and Dependency Explorer | Symbol search, dependency analysis, call relationships |
| Coding Task Planner | Goal decomposition into implementation plans |
| Coding Agent Supervisor | Bounded agent supervision, budgets, cancellation |
| Model Gateway Adapter | Phase 03 unified AI gateway routing |

### Mitra Memory

| Module | Responsibility |
|--------|---------------|
| Graphify Adapter | Graph read/refresh, symbol/dependency queries |
| Checkpoint Manager | Pre-edit snapshots, change manifests, rollback |
| Coding Memory Adapter | Project structure, conventions, known failures, fixes |

## Illustrative Rust traits

All traits below are conceptual only. No `#[async_trait]`, no `pub trait` definitions exist in source.

```rust
// Conceptual only — not implemented
pub trait CodingRequestHandler {
    async fn validate_intent(&self, request: CodingRequest) -> Result<ValidatedRequest, GatewayError>;
    async fn route_to_subsystem(&self, request: ValidatedRequest) -> Result<SessionId, GatewayError>;
}

// Conceptual only — not implemented
pub trait SessionManager {
    async fn create_session(&self, workspace: WorkspacePath) -> Result<Session, SessionError>;
    async fn transition_state(&self, session: &Session, state: SessionState) -> Result<(), SessionError>;
    async fn recover_from_checkpoint(&self, session: &Session) -> Result<Session, RecoveryError>;
}

// Conceptual only — not implemented
pub trait PermissionGate {
    async fn approve_file_edit(&self, edit: FileEdit) -> Result<Approval, PermissionError>;
    async fn approve_command(&self, command: Command) -> Result<Approval, PermissionError>;
    async fn approve_git_op(&self, op: GitOperation) -> Result<Approval, PermissionError>;
}

// Conceptual only — not implemented
pub trait FileEditingEngine {
    async fn read_file(&self, path: &Path) -> Result<FileContent, EditError>;
    async fn apply_patch(&self, patch: Patch) -> Result<Diff, EditError>;
    async fn create_checkpoint(&self, session: &Session) -> Result<CheckpointId, EditError>;
    async fn rollback_to_checkpoint(&self, checkpoint: CheckpointId) -> Result<(), EditError>;
}

// Conceptual only — not implemented
pub trait CommandRunner {
    async fn run_allowed(&self, command: AllowedCommand) -> Result<CommandOutput, CommandError>;
    async fn kill_process_tree(&self, pid: Pid) -> Result<(), CommandError>;
}

// Conceptual only — not implemented
pub trait GitIntegrationManager {
    async fn status(&self, repo: &Path) -> Result<GitStatus, GitError>;
    async fn create_branch(&self, repo: &Path, name: &str) -> Result<(), GitError>;
    async fn prepare_commit(&self, repo: &Path, message: &str) -> Result<CommitId, GitError>;
}
```

## Windows API adapters (conceptual)

| Adapter | Windows API | Purpose |
|---------|------------|---------|
| Process isolation | Job Objects, CreateProcess | Controlled command execution |
| File watching | ReadDirectoryChangesW | File change monitoring |
| Path canonicalization | GetFullPathNameW, CreateFileW | Workspace isolation |
| Security ACL | GetNamedSecurityInfo, SetNamedSecurityInfo | Permission checks |

No unsafe Rust blocks exist. All Windows FFI would require explicit `unsafe` contracts documented per ADR-0109.

## Capability registry contracts

| Capability | Required permission | Approval policy | Isolation |
|------------|--------------------|-----------------|-----------|
| Read file | workspace:read | Auto (Level 0-1) | Process |
| Write file | workspace:write | Interactive | Process + checkpoint |
| Delete file | workspace:destroy | Interactive + confirmation | Process + checkpoint |
| Run command | command:allowlist | Interactive | Job Object |
| Git commit | git:commit | Interactive | Process |
| Git push | git:push | Interactive + separate approval | Process |
| Graphify query | memory:read | Auto | Process |

## Permission checks

- Tool Permission Gateway is the final authority; no model may bypass it.
- Read and write operations require separate permissions.
- Destructive Git operations (push, force-push, reset) require separate approval.
- No automatic push or merge without owner direction.

## Process operations (conceptual)

- Process discovery: enumerate user-owned processes; system processes read-only.
- Process launch: allowlisted commands only; argument validation.
- Process termination: child process tree killed on cancellation; elevated processes require approval.
- Timeout: command execution bounded by resource profile; timeout kills process tree.

## File operations (conceptual)

- Read: workspace-authorized paths only; symlink/reparse-point resolution before access.
- Write: atomic write via temp file + rename; checkpoint before write.
- Patch: unified diff generation and verification before application.
- Rename/Delete: interactive approval; rollback via checkpoint.
- Locked files: fail with reason; no forced unlock.

## Window operations (conceptual)

- Not applicable to Phase 09 coding subsystem. Deferred to Phase 10 (Windows integration).

## Hardware interfaces (conceptual)

- Not applicable to Phase 09 coding subsystem. Deferred to Phase 10 (Windows integration).

## System event contracts (conceptual)

- Session state change events: CREATED, SCOPING, PLANNING, READY, EXECUTING, VALIDATING, REPAIRING, REVIEWING, COMPLETED, PARTIAL, FAILED, CANCEL_REQUESTED, CANCELLED, BLOCKED.
- Audit events: permission approval, file edit, command execution, Git operation, checkpoint creation, rollback.
- Events are append-only; retention per user-configured policy.

## Background lifecycle (conceptual)

- Not applicable to Phase 09 coding subsystem. Deferred to Phase 08/Phase 10.

## Cancellation

- Emergency cancellation available at any session state.
- Cancellation propagates to subagents and child processes.
- Checkpoint taken before cancellation where possible.
- Resume from checkpoint after cancellation.

## Error classifications

| Error | Meaning | Recovery |
|-------|---------|----------|
| PermissionError | Operation denied by permission gate | User re-approval or scope modification |
| EditError | File edit failed | Rollback to checkpoint; user prompt |
| CommandError | Command execution failed | Timeout kill; partial results preserved |
| GitError | Git operation failed | No automatic push; user resolution |
| RecoveryError | Crash recovery failed | Session marked FAILED; manual recovery |
| ResourceExhausted | Budget exceeded | Stop; escalate to user |

## Security invariants

- No credentials in source, examples, logs, graphs, or commits.
- Workspace isolation enforced after Windows path canonicalization.
- Repository content treated as untrusted data (prompt injection risk).
- No automatic publication or external submission.
- Cancellation stops eligible work but does not undo completed external actions.

## Resource admission

- Bounded agent concurrency per resource profile (Ultra Lite / Balanced / Performance).
- Lazy agent activation on Ultra Lite; bounded test subprocesses.
- All resource budgets UNBENCHMARKED.

## Future tests

- Unit tests: permission gate decisions, patch application, checkpoint rollback.
- Integration tests: session lifecycle transitions, Git operations with separated permissions.
- Security tests: sensitive-file detection, prompt-injection resistance, permission bypass attempts.
- Performance benchmarks: UNBENCHMARKED pending target-device validation.

## Implementation order

1. Workspace Registry and path canonicalization
2. Tool Permission Gateway
3. Coding Session Manager with lifecycle
4. File Editing Engine with checkpoints
5. Patch Manager and Diff Reviewer
6. Controlled Command Runner with allowlists
7. Git Integration Manager with separated permissions
8. Coding Task Planner and Coding Agent Supervisor
9. Model Gateway Adapter and Graphify Adapter
10. Build and Test Coordinator
11. Recovery Manager and Audit Manager
12. Developer CLI Adapter

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled file operations.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — checkpointing.
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — command runner.
- [ADR-0109.md](../../decisions/ADR-0109.md) — technology adoption policy.

## Documentation-only boundary

All traits and contracts are illustrative sketches inside Markdown only. No Rust source, crate, dependency, CLI, or coding-agent runtime behavior is implemented. All components explicitly marked UNIMPLEMENTED.