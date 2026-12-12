# Diff Review

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design diff generation, semantic change summaries, file-by-file review, risk classification, sensitive-file detection, dependency change review, generated-file review, user-change preservation, and unexpected modification detection for Mitra Code.

## Diff generation

| Aspect | Specification |
|--------|---------------|
| Format | Unified diff (standard `diff -u` format) |
| Context lines | 3 lines of context (configurable) |
| Binary files | Not diffed; change flagged as binary |
| Generated files | Excluded or flagged separately |
| Encoding | UTF-8 assumed; other encodings flagged |

## Semantic change summaries

| Element | Description |
|---------|-------------|
| Files changed | List with change type (added, modified, deleted) |
| Lines changed | Added and removed line counts per file |
| Symbols affected | Functions, classes, types modified |
| Dependencies changed | Import/export changes |
| Risk classification | Level 0–4 per file and overall |

## File-by-file review

- Each changed file presented with its diff.
- File risk classified independently.
- User can approve or reject per file.
- Rejected files excluded from commit.

## Risk classification

| Level | Criteria | Approval |
|-------|----------|----------|
| Level 0 | Test files, documentation, comments | None |
| Level 1 | Source changes, <50 lines, no external API | Standing authorization |
| Level 2 | Source changes, external API, config changes | Explicit approval |
| Level 3 | Security files (auth, crypto), >500 lines, irreversible | Fresh confirmation |
| Level 4 | Build scripts, CI configs, deployment files, secrets | Must not execute |

## Sensitive-file detection

| Pattern | Action |
|---------|--------|
| `*.pem`, `*.key`, `*.p12` | Block edit; flag for review |
| `.env`, `secrets.*` | Block edit; flag for review |
| `*credential*`, `*password*` | Block edit; flag for review |
| `*auth*`, `*crypto*` | Require Level 3 approval |
| `*secret*`, `*token*` | Require Level 3 approval |

## Dependency change review

- Dependency additions, removals, version changes flagged.
- Supply-chain risk assessed.
- Changelog reviewed for breaking changes.
- User approval required for all dependency changes.

## Generated-file review

- Generated files (build output, minified, transpiled) excluded from diff review by default.
- User can opt to include generated files.
- Generated file changes flagged for separate review.

## User-change preservation

- User's uncommitted changes never silently overwritten.
- Editor checks file modification time before edit.
- Conflict detected if user changed file since last read.
- User prompted to resolve before proceeding.

## Unexpected modification detection

- Files modified outside the plan flagged.
- Diff compared against expected changes.
- Unexpected modifications: user must approve or revert.

## Approval requirements

| Change type | Approval required |
|-------------|-------------------|
| Destructive edits (delete, replace large sections) | Explicit approval |
| Security-sensitive files (auth, crypto, credentials) | Fresh confirmation |
| Dependency changes | Explicit approval |
| Build scripts | Explicit approval |
| CI configurations | Explicit approval |
| Deployment files | Explicit approval |
| Secrets-related files | Must not execute |

## Diff review sequence

```mermaid
sequenceDiagram
    participant User as User
    participant Editor[File Editing Engine]
    participant Reviewer[Diff Reviewer]
    participant Permission[Tool Permission Gateway]

    Editor->>Reviewer: submit diff for review
    Reviewer->>Reviewer: generate semantic summary
    Reviewer->>Reviewer: classify risk per file
    Reviewer->>Reviewer: detect sensitive files
    alt high risk or sensitive
        Reviewer->>User: present diff with risk flags
        User->>Reviewer: approve / reject per file
        alt approved
            Reviewer->>Permission: request commit authorization
            Permission-->>Reviewer: commit authorized
        else rejected
            Reviewer->>Editor: reject changes
        end
    else low risk
        Reviewer->>Permission: request standing authorization
        Permission-->>Reviewer: approved within scope
    end
    Reviewer-->>Editor: review complete
```

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing operations.
- [GIT_INTEGRATION.md](GIT_INTEGRATION.md) — Git commit and push permissions.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No diff reviewer exists. No diff generation, semantic summaries, risk classification, or sensitive-file detection is implemented. All concepts are proposed contracts inside Markdown only.
