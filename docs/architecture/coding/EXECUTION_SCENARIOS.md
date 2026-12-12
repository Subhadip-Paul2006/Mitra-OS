# Coding Execution Scenarios

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by this document. All scenarios are proposed contracts, not implemented behavior.

## Purpose

Document end-to-end execution scenarios for the Mitra Code subsystem (Phase 09). Each scenario describes a coding task from request through completion, including approvals, edits, validation, and review. Scenarios are illustrative and UNBENCHMARKED against target hardware.

## Scenario 1: Explain code

1. User requests an explanation of a repository function via CLI or voice.
2. Coding Request Gateway validates workspace authorization and intent.
3. Coding Session Manager creates a session (CREATED).
4. Repository Discovery Engine detects repository structure.
5. Graphify Adapter loads symbol index for the target function.
6. Coding Task Planner decomposes the explanation task.
7. Model Gateway Adapter routes to an appropriate model.
8. Explanation is generated from repository context only; no external code sent.
9. Session transitions to COMPLETED.
10. Audit and Observability Manager records the event.

## Scenario 2: Inspect repository

1. User requests repository structure and metadata.
2. Workspace Registry authorizes the root path.
3. Repository Discovery Engine enumerates branches, worktrees, dirty state.
4. Symbol and Dependency Explorer queries the Graphify index.
5. Results presented as read-only repository summary.
6. Session transitions to COMPLETED.

## Scenario 3: Find bugs

1. User requests bug analysis for a specific module.
2. Session created; workspace authorized.
3. Graphify Adapter loads symbol and dependency graph.
4. Coding Task Planner generates analysis plan with acceptance criteria.
5. Tool Permission Gateway approves read-only inspection.
6. Model identifies potential issues from repository context.
7. Diff Reviewer flags sensitive-file changes if any fixes proposed.
8. Session transitions to REVIEWING or COMPLETED.

## Scenario 4: Implement feature

1. User requests a new feature with scope and acceptance criteria.
2. Session created; workspace authorized.
3. Coding Task Planner decomposes into implementation steps.
4. Tool Permission Gateway approves each file edit before application.
5. File Editing Engine applies controlled edits; Checkpoint Manager snapshots before each edit.
6. Patch Manager generates diffs; Diff Reviewer classifies risk.
7. Build and Test Coordinator runs builds and tests.
8. Git Integration Manager prepares branch and commit (no automatic push).
9. User reviews diff; approves or rejects.
10. Session transitions to COMPLETED, PARTIAL, or FAILED.

## Scenario 5: Refactor

1. User requests refactoring of a module with bounded scope.
2. Session created; workspace authorized.
3. Symbol and Dependency Explorer identifies all references.
4. Coding Task Planner generates refactor plan with impact estimation.
5. Tool Permission Gateway approves each edit.
6. File Editing Engine applies changes atomically per file.
7. Build and Test Coordinator validates after each step.
8. Diff Reviewer presents full diff for user review.
9. Session transitions to COMPLETED or PARTIAL.

## Scenario 6: Write tests

1. User requests tests for a specific module.
2. Session created; workspace authorized.
3. Coding Task Planner identifies test targets and acceptance criteria.
4. File Editing Engine creates test files under the workspace.
5. Build and Test Coordinator runs the new tests.
6. Results presented to user; session transitions to COMPLETED or FAILED.

## Scenario 7: Fix failing tests

1. User requests fixing failing tests in a module.
2. Session created; workspace authorized.
3. Build and Test Coordinator captures failing test output.
4. Coding Task Planner generates repair plan (bounded iterations).
5. Loop Engineering enforces iteration budget; escalates to user on exhaustion.
6. File Editing Engine applies fixes; Checkpoint Manager snapshots.
7. Build and Test Coordinator re-runs tests.
8. Session transitions to COMPLETED, PARTIAL, or FAILED.

## Scenario 8: Update dependencies

1. User requests dependency updates with risk assessment.
2. Session created; workspace authorized.
3. Repository Discovery Engine reads manifest files (Cargo.toml, package.json, etc.).
4. Coding Task Planner evaluates update impact.
5. Tool Permission Gateway approves manifest edits.
6. File Editing Engine applies changes; Build and Test Coordinator validates.
7. Diff Reviewer flags dependency changes as sensitive.
8. Session transitions to COMPLETED or REVIEWING.

## Scenario 9: Improve documentation

1. User requests documentation improvements for a module.
2. Session created; workspace authorized.
3. Coding Task Planner identifies files needing documentation.
4. File Editing Engine creates or edits documentation files.
5. Diff Reviewer presents changes for review.
6. Session transitions to COMPLETED.

## Scenario 10: Review PR

1. User requests review of a proposed pull request.
2. Session created; workspace authorized.
3. Git Integration Manager fetches PR diff (read-only).
4. Diff Reviewer classifies risk and detects sensitive files.
5. Model generates review summary from repository context.
6. Results presented to user; no automatic approval or merge.
7. Session transitions to COMPLETED.

## Scenario 11: Analyze performance

1. User requests performance analysis of a module.
2. Session created; workspace authorized.
3. Symbol and Dependency Explorer identifies hot paths.
4. Model analyzes from repository context; no live profiling unless authorized.
5. Recommendations presented with resource impact notes.
6. Session transitions to COMPLETED.

## Scenario 12: Investigate security issues

1. User requests security review of a module.
2. Session created; workspace authorized.
3. Coding Security principles applied: no credentials in output, sensitive files flagged.
4. Model identifies potential issues from repository context.
5. Diff Reviewer flags any proposed changes to security-sensitive files.
6. Findings presented; no automatic remediation.
7. Session transitions to COMPLETED.

## Scenario 13: Prepare commit

1. User requests staging and preparing a commit.
2. Session created; workspace authorized.
3. Git Integration Manager presents changed files and diffs.
4. Tool Permission Gateway approves the commit operation.
5. Commit message drafted; user reviews and approves.
6. No automatic push; push requires separate approval.
7. Session transitions to COMPLETED.

## Scenario 14: Prepare PR

1. User requests preparing a pull request.
2. Session created; workspace authorized.
3. Git Integration Manager creates branch and stages changes.
4. Diff Reviewer presents full diff summary.
5. User approves PR description and target branch.
6. No automatic push or PR creation on remote; requires separate authorization.
7. Session transitions to COMPLETED.

## Scenario 15: Migrate architecture

1. User requests architectural migration with bounded scope.
2. Session created; workspace authorized.
3. Coding Task Planner decomposes migration into steps with acceptance criteria.
4. Tool Permission Gateway approves each step.
5. File Editing Engine applies changes; Checkpoint Manager snapshots.
6. Build and Test Coordinator validates after each step.
7. Loop Engineering enforces iteration budget.
8. Session transitions to COMPLETED, PARTIAL, or FAILED.

## Session state transitions per scenario

| Scenario | Primary states | Risk level | Approval required |
|----------|---------------|------------|-------------------|
| Explain code | CREATED → SCOPING → PLANNING → COMPLETED | Level 0 (read) | No |
| Inspect repository | CREATED → SCOPING → COMPLETED | Level 0 (read) | No |
| Find bugs | CREATED → SCOPING → PLANNING → REVIEWING → COMPLETED | Level 1 (read + analysis) | No |
| Implement feature | CREATED → ... → EXECUTING → VALIDATING → REVIEWING → COMPLETED | Level 2 (write) | Yes |
| Refactor | CREATED → ... → EXECUTING → VALIDATING → REVIEWING → COMPLETED | Level 2 (write) | Yes |
| Write tests | CREATED → ... → EXECUTING → VALIDATING → COMPLETED | Level 1 (write tests) | Yes |
| Fix failing tests | CREATED → ... → EXECUTING → REPAIRING → VALIDATING → COMPLETED | Level 2 (write) | Yes |
| Update dependencies | CREATED → ... → EXECUTING → VALIDATING → REVIEWING → COMPLETED | Level 3 (manifest + build) | Yes |
| Improve documentation | CREATED → ... → EXECUTING → REVIEWING → COMPLETED | Level 1 (write docs) | Yes |
| Review PR | CREATED → SCOPING → PLANNING → REVIEWING → COMPLETED | Level 0 (read) | No |
| Analyze performance | CREATED → SCOPING → PLANNING → COMPLETED | Level 0 (read) | No |
| Investigate security issues | CREATED → SCOPING → PLANNING → REVIEWING → COMPLETED | Level 1 (read + analysis) | No |
| Prepare commit | CREATED → ... → REVIEWING → COMPLETED | Level 2 (Git write) | Yes |
| Prepare PR | CREATED → ... → REVIEWING → COMPLETED | Level 3 (Git + remote prep) | Yes |
| Migrate architecture | CREATED → ... → EXECUTING → VALIDATING → REVIEWING → COMPLETED | Level 3 (multi-file write) | Yes |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states and transitions.
- [CODING_TASK_TYPES.md](CODING_TASK_TYPES.md) — task classes and risk levels.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled file operations.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations and permissions.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — checkpointing.
- [LOOP_ENGINEERING.md](LOOP_ENGINEERING.md) — bounded iteration.

## Documentation-only boundary

All scenarios are proposed contracts inside Markdown only. No coding agent, session manager, or execution engine exists. No Rust source, crate, dependency, or CLI is implemented.