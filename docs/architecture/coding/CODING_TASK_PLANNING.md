# Coding Task Planning

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design coding task planner for goal interpretation, acceptance criteria, repository inspection, file impact estimation, implementation steps, test strategy, rollback strategy, risk assessment, approval checkpoints, and dependency ordering. Separates user requirements from agent assumptions and verified repository facts.

## Planning workflow

1. **Goal interpretation**: Parse user request into well-defined coding objective.
2. **Acceptance criteria**: Define measurable completion criteria.
3. **Repository inspection plan**: Identify files, symbols, dependencies to inspect.
4. **File impact estimation**: Estimate number of files and lines affected.
5. **Implementation steps**: Ordered list of atomic implementation steps.
6. **Test strategy**: Define tests to run before and after changes.
7. **Rollback strategy**: Define checkpoints and rollback points.
8. **Risk assessment**: Classify risk level and identify sensitive files.
9. **Approval checkpoints**: Identify points requiring user approval.
10. **Dependency ordering**: Order steps by dependency constraints.

## Plan output (conceptual)

```yaml
# Conceptual only; not executable
plan:
  id: "plan-001"
  goal: "Add OAuth authentication to login endpoint"
  acceptance_criteria:
    - "Login endpoint accepts OAuth tokens"
    - "Unit tests pass for OAuth validation"
    - "No regression in existing login flow"
  repository_inspection:
    - "src/auth/mod.rs"
    - "src/main.rs"
    - "Cargo.toml"
  file_impact_estimate:
    files_changed: 3
    lines_added: 150
    lines_removed: 20
  implementation_steps:
    - id: "step-1"
      type: "add_dependency"
      file: "Cargo.toml"
      description: "Add OAuth crate dependency"
    - id: "step-2"
      type: "create_file"
      file: "src/auth/oauth.rs"
      description: "Implement OAuth token validation"
    - id: "step-3"
      type: "modify_file"
      file: "src/auth/mod.rs"
      description: "Integrate OAuth into login flow"
  test_strategy:
    - "cargo test auth::oauth"
    - "cargo test --lib"
  rollback_strategy:
    - checkpoint: "pre-edit"
    - rollback: "restore all modified files"
  risk_level: Level2
  approval_checkpoints:
    - after: "step-1" (dependency change)
    - after: "step-3" (modifies login flow)
  dependency_ordering:
    - "step-1 before step-2"
    - "step-2 before step-3"
  assumptions:
    - "OAuth crate API is stable"
  verified_facts:
    - "Cargo.toml exists at workspace root"
    - "src/auth/mod.rs exists"
```

## Plan components

| Component | Description |
|-----------|-------------|
| Goal | Plain-language coding objective |
| Acceptance criteria | Measurable completion criteria |
| Repository inspection | Files and symbols to inspect before planning |
| File impact estimate | Estimated files changed, lines added/removed |
| Implementation steps | Atomic steps with type, file, description |
| Test strategy | Tests to run before/after changes |
| Rollback strategy | Checkpoints and rollback points |
| Risk assessment | Risk level and sensitive files |
| Approval checkpoints | Points requiring user approval |
| Dependency ordering | Step ordering constraints |
| Assumptions | Agent assumptions requiring verification |
| Verified facts | Repository facts confirmed by inspection |

## Separation of concerns

| Category | Source | Trust level |
|----------|--------|-------------|
| User requirements | User request | Highest (explicit intent) |
| Agent assumptions | Planner inference | Medium (requires verification) |
| Verified repository facts | File system inspection | High (observed) |
| Proposed changes | Plan output | Medium (requires review) |

## Explicit clarification

The planner must request explicit clarification when:
- A missing decision would materially affect safety or correctness.
- The user request is ambiguous about file scope.
- Risk level cannot be determined without more information.
- Multiple implementation approaches exist with different trade-offs.

## Approval checkpoints

| Checkpoint type | Approval required |
|-----------------|-------------------|
| Plan approval | Before any edits |
| Dependency changes | Before modifying lockfiles/manifests |
| Security-sensitive file edits | Before editing auth, crypto, credential files |
| Commit preparation | Before creating Git commit |
| Push/pull request creation | Before external publication |
| External network calls | Before any network access |

## Risk assessment in planning

| Factor | Risk impact |
|--------|-------------|
| External write (network, commit, push) | Higher |
| Security-sensitive files (auth, crypto) | Higher |
| Large diff size (>1000 lines) | Higher |
| Many files changed (>10) | Higher |
| No test coverage | Higher |
| Irreversible action | Higher |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states including PLANNING.
- [CODING_TASK_TYPES.md](CODING_TASK_TYPES.md) — task types and risk levels.
- [WORKSPACE_MANAGEMENT.md](WORKSPACE_MANAGEMENT.md) — workspace authorization.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff review at checkpoints.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git approval checkpoints.

## Documentation-only boundary

No coding task planner exists. No goal interpretation, acceptance criteria, file impact estimation, or rollback strategy is implemented. All planning concepts are proposed contracts inside Markdown only.
