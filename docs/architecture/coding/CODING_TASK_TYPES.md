# Coding Task Types

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Define coding task types for Mitra Code. Each type specifies required permissions, expected artifacts, risk level, tool access, approval policy, validation requirements, resource budget, and cancellation behavior. Read-only analysis tasks are distinguished from modifying tasks.

## Task types

### 1. Explain code

**Example**: explain how the authentication middleware works.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read |
| Expected artifacts | Explanation text with file/symbol references |
| Risk level | Level 0 (deterministic local read) |
| Tool access | Symbol explorer, file reader |
| Approval policy | None (standing read permission) |
| Validation | Citations verified against source |
| Resource budget | Bounded context window |
| Cancellation | Immediate; no side effects |

### 2. Inspect repository

**Example**: inspect this repository structure and summarize it.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read |
| Expected artifacts | Repository structure summary, key components |
| Risk level | Level 0 |
| Tool access | Repository discovery, Graphify adapter |
| Approval policy | None |
| Validation | Structure verified against filesystem |
| Resource budget | Bounded indexing |
| Cancellation | Immediate; no side effects |

### 3. Find bugs

**Example**: find bugs in the payment module.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read |
| Expected artifacts | Bug report with locations and severity |
| Risk level | Level 0–1 |
| Tool access | Symbol explorer, test runner (read-only) |
| Approval policy | None for analysis; approval before fix |
| Validation | Reproduction steps required |
| Resource budget | Bounded analysis loops |
| Cancellation | Stops analysis; no file changes |

### 4. Implement feature

**Example**: implement user authentication with OAuth.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write, command execution |
| Expected artifacts | Source code changes, tests, documentation |
| Risk level | Level 2 (external write if commits; Level 1 for local edits) |
| Tool access | File editor, patch manager, test runner, build tools |
| Approval policy | Plan approval before edits; diff review approval before commit |
| Validation | Tests pass, diff reviewed |
| Resource budget | Bounded iterations, file count, diff size |
| Cancellation | Stops edits; checkpoint rollback available |

### 5. Refactor

**Example**: refactor the database layer to use async/await.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write |
| Expected artifacts | Refactored code with behavior preserved |
| Risk level | Level 1–2 |
| Tool access | File editor, symbol explorer, test runner |
| Approval policy | Plan approval; test pass required |
| Validation | Existing tests pass, no behavior change |
| Resource budget | Bounded file count and iterations |
| Cancellation | Checkpoint rollback |

### 6. Write tests

**Example**: generate tests for the calculator module.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write (test files only) |
| Expected artifacts | Test files with coverage |
| Risk level | Level 1 |
| Tool access | File editor, test runner |
| Approval policy | Standing authorization for test files |
| Validation | Tests execute and pass |
| Resource budget | Bounded test generation |
| Cancellation | Partial test files preserved |

### 7. Fix failing tests

**Example**: fix the failing integration tests.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write |
| Expected artifacts | Fixed code, test results |
| Risk level | Level 1–2 |
| Tool access | Test runner, file editor, error diagnosis |
| Approval policy | Diagnosis approval before code change |
| Validation | Tests pass, no regressions |
| Resource budget | Bounded repair iterations (max 5 default) |
| Cancellation | Checkpoint rollback |

### 8. Update dependencies

**Example**: update all outdated dependencies.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write, network (package registry) |
| Expected artifacts | Updated lockfiles, changelog |
| Risk level | Level 2 (supply-chain risk) |
| Tool access | Package manager, build tools |
| Approval policy | Explicit approval for dependency changes |
| Validation | Builds pass, tests pass |
| Resource budget | Bounded network and build time |
| Cancellation | Lockfile rollback |

### 9. Improve documentation

**Example**: update the API documentation for v2.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write (doc files) |
| Expected artifacts | Updated documentation |
| Risk level | Level 1 |
| Tool access | File editor, documentation generator |
| Approval policy | Standing authorization for docs |
| Validation | Links valid, examples correct |
| Resource budget | Minimal |
| Cancellation | File rollback |

### 10. Review pull request

**Example**: review PR #123 for security issues.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read, Git read |
| Expected artifacts | Review comments with severity |
| Risk level | Level 0 (read-only) |
| Tool access | Git adapter, symbol explorer, research |
| Approval policy | None for review; approval before posting comments |
| Validation | Comments cite specific lines |
| Resource budget | Bounded analysis |
| Cancellation | Immediate |

### 11. Analyze performance

**Example**: profile the request handler for bottlenecks.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read, command execution (profiling) |
| Expected artifacts | Performance report with measurements |
| Risk level | Level 1 |
| Tool access | Profiler, test runner, build tools |
| Approval policy | Approval before profiling execution |
| Validation | Measurements reproducible |
| Resource budget | Bounded profiling time |
| Cancellation | Profiler terminated |

### 12. Investigate security issues

**Example**: audit the codebase for SQL injection vulnerabilities.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read |
| Expected artifacts | Security findings with severity and locations |
| Risk level | Level 0–1 |
| Tool access | Symbol explorer, code scanner, research |
| Approval policy | None for analysis |
| Validation | Findings verified against source |
| Resource budget | Bounded scanning |
| Cancellation | Immediate |

### 13. Prepare a commit

**Example**: prepare a commit with the authentication changes.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Git read/write (staging and commit) |
| Expected artifacts | Commit object ready for user review |
| Risk level | Level 2 |
| Tool access | Git integration manager |
| Approval policy | Explicit approval before commit creation |
| Validation | Diff staged correctly, commit message reviewed |
| Resource budget | Minimal |
| Cancellation | Staged changes preserved |

### 14. Prepare a pull request

**Example**: open a pull request for the feature branch.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Git read/write (push), network (hosting API) |
| Expected artifacts | Pull request URL |
| Risk level | Level 3 (external write) |
| Tool access | Git integration manager, hosting connector |
| Approval policy | Fresh explicit confirmation before push and PR creation |
| Validation | Branch up to date, tests pass |
| Resource budget | Bounded network |
| Cancellation | Branch preserved locally |

### 15. Migrate project architecture

**Example**: migrate from REST to gRPC.

| Attribute | Specification |
|-----------|---------------|
| Permissions | Workspace read/write, command execution |
| Expected artifacts | Migrated codebase, migration report |
| Risk level | Level 3 (high-impact) |
| Tool access | All coding tools |
| Approval policy | Fresh explicit confirmation at each phase |
| Validation | Full test suite, manual review |
| Resource budget | Large bounded budget, phased execution |
| Cancellation | Phased rollback to last checkpoint |

## Read-only vs modifying tasks

| Category | Examples | Default permissions |
|----------|----------|---------------------|
| Read-only analysis | Explain code, Inspect repository, Find bugs, Review PR, Security investigation | Workspace read only |
| Modifying (local) | Implement feature, Refactor, Write tests, Fix tests, Documentation | Workspace read/write + command execution |
| Modifying (external) | Update dependencies, Prepare commit, Prepare PR, Migrate architecture | Workspace read/write + network + Git write |

Read-only tasks never modify files. Modifying tasks require plan approval and diff review. External-modifying tasks require fresh explicit confirmation.

## Risk levels

| Level | Meaning | Approval required |
|-------|---------|-------------------|
| Level 0 | Deterministic local read | None (standing user permission) |
| Level 1 | Low-risk reversible local action | Standing authorization or explicit approval |
| Level 2 | External write or irreversible local action | Appropriate approval or narrowly scoped standing authorization |
| Level 3 | High-impact or irreversible action | Fresh explicit confirmation |
| Level 4 | Prohibited or unsupported action | Must not execute |

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CODING_SESSION_LIFECYCLE.md](CODING_SESSION_LIFECYCLE.md) — session states.
- [CODING_TASK_PLANNING.md](CODING_TASK_PLANNING.md) — task decomposition.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff review and approval.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git permissions.

## Documentation-only boundary

No coding task execution exists. No file editing, command execution, or Git operations are implemented. All task types are proposed contracts inside Markdown only.
