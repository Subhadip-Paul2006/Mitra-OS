# Coding UX

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Define user experience for coding operations: approval prompts, progress reporting, status displays, diff review, error messages, session history, cancellation, and recovery UX. Interactive approval for consequential actions. Noninteractive mode for scripting. Clear status at every session state. No dark patterns. No hidden auto-execution.

## Approval prompts

- Consequential actions (file edits, commits, pushes) require interactive approval.
- Approval prompts show: action, scope, risk level, affected files, model rationale.
- User can approve, reject, or modify scope.
- Noninteractive mode: approval must be pre-configured or command fails with exit code 2.
- Approval decisions logged with rationale.

## Progress reporting

- Streaming progress updates during execution.
- Current loop iteration and budget shown.
- Command execution progress shown where supported.
- Model call latency and token usage visible when enabled.
- Session status always accessible via `mitra code status`.

## Diff review

- Pending changes shown before approval.
- Unified diff format with file paths and line numbers.
- Semantic summaries where available.
- Sensitive-file changes highlighted.
- User can accept, reject, or edit individual hunks.

## Error messages

- Structured error messages with suggestions.
- Exit codes: 0 success, 1 error, 2 approval required, 3 cancelled, 4 permission denied, 5 validation failure.
- Recovery options suggested when available.
- No stack traces exposed to end user by default.

## Session history

- History of all sessions in workspace.
- Session states: CREATED, SCOPING, AWAITING_APPROVAL, PLANNING, READY, EXECUTING, VALIDATING, REPAIRING, REVIEWING, COMPLETED, PARTIAL, FAILED, CANCEL_REQUESTED, CANCELLED, BLOCKED.
- History filterable by state, date, task type.
- Checkpoints listed per session for recovery.

## Cancellation

- Emergency cancellation available at any time.
- Cancellation propagates to subagents and child processes.
- Checkpoint taken before cancellation where possible.
- Resume from checkpoint after cancellation.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [DEVELOPER_CLI.md](DEVELOPER_CLI.md) — CLI commands and exit codes.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — session recovery.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No coding UX exists. No approval prompts, progress reporting, diff review, or session history is implemented. All concepts are proposed contracts inside Markdown only.
