# Coding Workspace — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, coding agent integration, or workspace implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed coding workspace integrated with Phase 09 coding agent architecture: repository selection, workspace authorization, coding plan, agent activity, changed files, diff review, test results, permission requests, git status, checkpoints, rollback options. Does not give the GUI broader execution permissions than the underlying coding subsystem.

## Core behaviors

- **Repository selection**: user selects a local repository; workspace authorized before any coding action.
- **Workspace authorization**: each repository requires explicit authorization; revocable at any time.
- **Coding plan**: proposed plan shown before execution; user approves or edits.
- **Agent activity**: real-time indicator of what the coding agent is doing.
- **Changed files**: list of files modified by the agent, with diff review.
- **Diff review**: side-by-side diff of proposed changes; user approves/rejects per file.
- **Test results**: pass/fail summary for tests run by the agent; failures shown inline.
- **Permission requests**: consequential file operations require confirmation.
- **Git status**: current branch, modified files, commit status shown (read-only).
- **Checkpoints**: automatic or manual checkpoints before major changes.
- **Rollback options**: user may roll back to a previous checkpoint; rollback confirmed before execution.

## Permission boundaries

- The GUI does not have broader execution permissions than the underlying coding subsystem.
- All file writes require workspace authorization and per-operation confirmation where consequential.
- No silent commits or pushes.

## Error states

- Repository not found: "Repository not accessible" with re-selection action.
- Authorization required: "Authorize workspace" with permission-center action.
- Diff conflict: conflict shown with manual-resolution option.
- Test failure: failure details shown with retry/abort action.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Phase 09 Coding Agent Architecture](../../coding/INDEX.md) — baseline (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
