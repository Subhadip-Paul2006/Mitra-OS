# Context Engineering

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design context selection for coding tasks, integrating with Phase 03 (model gateway) and Phase 04 (memory). Context is scoped to relevant files, symbols, dependencies, tests, errors, prior attempts, recent diffs, project memory, and official documentation. Entire repositories are never dumped into prompts.

## Context sources

| Source | Purpose | Priority |
|--------|---------|----------|
| User request | Goal and constraints | Highest |
| Repository instructions | Project conventions, constraints | High |
| Relevant files | Files impacted by the task | High |
| Related symbols | Symbols referenced by relevant files | High |
| Dependency graph | Import/export relationships | Medium |
| Existing tests | Test patterns and expectations | Medium |
| Error output | Compilation/test failures | High during repair |
| Prior attempts | Previous edits and outcomes | Medium |
| Recent diffs | Recent changes to same files | Medium |
| Project memory | Coding conventions, known failures | Low |
| Official documentation | API references, migration guides | Medium |

## Context selection rules

- File relevance determined by symbol references and dependency graph.
- Files outside workspace excluded.
- Protected paths excluded from context.
- Context sorted by relevance score.
- Lower-priority sources truncated first when budget exceeded.

## Token budget

| Profile | Context budget | Notes |
|---------|---------------|-------|
| Ultra Lite | Small (4 KB estimated) | Compression preferred |
| Balanced | Moderate (8 KB estimated) | Selective inclusion |
| Performance | Larger (16 KB estimated) | More context included |

All token budgets UNBENCHMARKED; actual values depend on model and task.

## Context compression

- Summarize large files rather than including full content.
- Extract only relevant symbols and imports from source files.
- Truncate error output to relevant stack frames.
- Replace repetitive patterns with placeholders.
- Include truncation markers where content is removed.

## Source provenance

- Every context item tagged with source file, line range, and extraction method.
- Graphify-derived items tagged as graph-verified or unverified.
- User-requested items tagged as explicit.
- Stale items flagged for refresh.

## Staleness detection

- Context items flagged stale when source file changes.
- Graph-derived items flagged stale when graph is outdated.
- Stale items refreshed before use or excluded from context.
- User notified when critical context is stale.

## Sensitive-data filtering

- Credentials, secrets, health data, financial data excluded from context.
- `.env`, `secrets.json`, credential files excluded.
- Personal health information excluded.
- Audit records redacted by default.
- Filtering rules applied before context reaches model.

## Context engineering workflow

1. User submits coding request.
2. Context engine identifies relevant files via workspace registry and repository discovery.
3. Graphify adapter provides symbol and dependency relationships.
4. Context items selected by priority and relevance.
5. Token budget enforced; compression applied if needed.
6. Sensitive-data filtering applied.
7. Context assembled with source provenance tags.
8. Context delivered to model gateway for task planning.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [GRAPHIFY_INTEGRATION.md](GRAPHIFY_INTEGRATION.md) — graph-based context.
- [REPOSITORY_DISCOVERY.md](REPOSITORY_DISCOVERY.md) — file and symbol discovery.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — model gateway integration.
- [CODING_MEMORY.md](CODING_MEMORY.md) — project memory as context source.
- docs/architecture/runtime/CONFIGURATION.md — configuration model.

## Documentation-only boundary

No context engine exists. No context selection, compression, staleness detection, or sensitive-data filtering is implemented. All concepts are proposed contracts inside Markdown only.
