# Repository Discovery

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design repository detection, structure analysis, multi-repository support, nested repositories, Git worktrees, branch detection, dirty working trees, ignore rules, symbol indexes, dependency discovery, file classification, and generated-file detection for Mitra Code.

## Repository detection

| Signal | Method | Confidence |
|--------|--------|------------|
| `.git` directory | Filesystem check | High |
| Version control files (.hg, .svn) | Filesystem check | High |
| Build manifest (Cargo.toml, package.json, etc.) | Filesystem check | Medium |
| Project README | Filesystem check | Low |

## Repository structure

| Element | Description |
|---------|-------------|
| Repository root | Directory containing `.git` |
| Working tree | All files under root |
| Git index | Staged changes |
| Branches | Local and remote branches |
| Worktrees | Additional checked-out trees |
| Remotes | Configured remote repositories |
| Tags | Version tags |
| Submodules | Nested repositories as submodules |

## Multi-repository projects

- Multiple independent repositories under one workspace.
- Each repository independently registered and tracked.
- Cross-repository dependencies identified via package manifests.
- Unified session can span multiple repositories with separate permissions.

## Nested repositories

- Git repositories inside other Git repositories detected.
- Nested repositories flagged as potential submodules.
- User prompted before operating on nested repositories.
- Symlink-based nesting resolved after canonicalization.

## Git worktrees

- `git worktree list` used to discover worktrees.
- Each worktree treated as a separate checkout.
- Branch detection per worktree.
- Worktree paths canonicalized for workspace isolation.

## Branch detection

- Current branch via `git branch --show-current`.
- Local branches via `git branch`.
- Remote branches via `git branch -r`.
- HEAD state (detached, merging, rebasing) detected.
- Branch names validated for safe characters.

## Dirty working trees

- `git status --porcelain` used to detect changes.
- Untracked, modified, staged, deleted, renamed files identified.
- User notified before edits if workspace is dirty.
- Dirty state persisted in session record.

## Ignore rules

- `.gitignore` patterns parsed for file discovery exclusions.
- `.mitraignore` (proposed) for coding-specific exclusions.
- Patterns: exact match, wildcard, directory negation.
- Ignore rules cached per repository.

## Symbol indexes

- Tree-sitter parsers (proposed) for language-specific symbol extraction.
- Symbols: functions, classes, interfaces, types, variables, imports.
- Symbol index stored per repository.
- Incremental updates on file change.

## Dependency discovery

- Cargo.toml (Rust), package.json (Node.js), requirements.txt (Python), pom.xml (Java), etc.
- Dependency tree parsed from lockfiles where available.
- External dependencies distinguished from internal modules.
- Dependency graph exported to Graphify for impact analysis.

## File classification

| Class | Examples | Analysis depth |
|-------|----------|----------------|
| Source | .rs, .py, .js, .ts, .java, .cpp | Full (symbols, dependencies) |
| Test | *_test.rs, *.test.js, test_*.py | Full (test cases) |
| Config | Cargo.toml, package.json, .env | Medium (keys only) |
| Documentation | .md, .rst, .txt | Light (structure only) |
| Generated | build/, target/, dist/, node_modules/ | None (excluded) |
| Binary | .exe, .dll, .so, .pyc | None (excluded) |

## Generated-file detection

- Build output directories detected by name patterns.
- `.gitignore` generated-file exclusions honored.
- Generated files excluded from symbol indexing and diff review.
- User can override classification per file.

## Windows-specific concerns

- Drive letters (C:, D:, etc.) resolved.
- UNC paths (\\server\share) supported.
- Reparse points and junction points resolved.
- Symlinks resolved recursively.
- Case-insensitive path normalization.
- Long path support (`\\?\` prefix).
- File locking respected (exclusive locks block edits).
- Windows ACLs checked for operation permissions.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [WORKSPACE_MANAGEMENT.md](WORKSPACE_MANAGEMENT.md) — workspace isolation.
- [GRAPHIFY_INTEGRATION.md](GRAPHIFY_INTEGRATION.md) — symbol/dependency graph.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git operations.
- docs/architecture/runtime/WINDOWS_PROCESS_MODEL.md — Windows process constraints.

## Documentation-only boundary

No repository discovery engine exists. No repository detection, symbol indexing, or dependency discovery is implemented. All concepts are proposed contracts inside Markdown only.
