# Graphify Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design Graphify integration as a repository intelligence capability for Mitra Code. Graphify provides symbol navigation, dependency exploration, call relationships, impact analysis, context selection, and graph freshness checks.

## Graphify capabilities (researched)

Graphify is an AST-based knowledge graph extractor for repository exploration. It is not part of the production runtime and is used only for documentation and architecture artifacts.

| Capability | Supported | Notes |
|------------|-----------|-------|
| Symbol extraction | Yes | AST-based per language |
| Dependency exploration | Yes | Cross-file relationships |
| Call relationships | Yes | Language-dependent |
| Impact analysis | Yes | Via graph traversal |
| Context selection | Proposed | Scoped subgraph queries |
| Incremental refresh | Yes | Watch mode available |
| Graph freshness checks | Proposed | Compare graph vs filesystem |
| Graph cache invalidation | Proposed | On file change |
| Fallback when unavailable | Proposed | Direct repository inspection |

## Initial graph indexing

- Full AST extraction of all supported source files in workspace.
- Graph saved to `graphify-out/graph.json`.
- Community detection and labeling.
- Initial node/edge/community counts recorded.
- Warnings logged for unsupported files.

## Incremental refresh

- `scripts/graphify-refresh.ps1` re-extracts changed files.
- Graph backed up before refresh.
- Community set changed since labeling noted.
- Refresh result: nodes, edges, communities after update.

## Symbol navigation

- `graphify query "<question>"` returns scoped subgraph.
- `graphify path "<A>" "<B>"` returns relationships between two symbols.
- `graphify explain "<concept>"` returns focused concept explanation.
- Results verified against source files (graph claims are not trusted blindly).

## Dependency exploration

- Call graph traversal from entry points.
- Dependency direction: caller → callee.
- Impact analysis: which files are affected by a change.
- Reverse dependency: which files depend on a given symbol.

## Graph freshness checks

- Compare graph.json mtime against source file mtimes.
- Detect files changed since last graph extraction.
- Flag graph as stale when source changes detected.
- User prompted to refresh before relying on graph data.

## Graph cache invalidation

- Invalidate on file modification, deletion, or creation.
- Invalidate on branch switch (different source set).
- Invalidate on workspace root change.
- Incremental refresh preferred over full re-extraction.

## Fallback when Graphify unavailable

- Direct repository inspection via filesystem traversal.
- Symbol search via grep/ripgrep on source files.
- Dependency discovery via package manifest parsing.
- Reduced intelligence; user notified of degraded mode.

## Verification against source

- Graphify results are untrusted data; verify against actual source files.
- Symbol existence confirmed by reading source.
- Call relationships confirmed by code inspection.
- Impact analysis results confirmed by manual review.

## Windows-specific concerns

- Drive letters, UNC paths, reparse points, symlinks resolved.
- Case-insensitive path normalization.
- Long path support.
- File locking during graph extraction.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [REPOSITORY_DISCOVERY.md](REPOSITORY_DISCOVERY.md) — symbol indexes and dependency discovery.
- [CONTEXT_ENGINEERING.md](CONTEXT_ENGINEERING.md) — context selection using graph.
- AGENTS.md graphify rules — Graphify usage guidelines.

## Documentation-only boundary

No Graphify adapter exists. No graph indexing, refresh, symbol navigation, or impact analysis is implemented. All concepts are proposed contracts inside Markdown only. Graphify is used for repository exploration and architecture artifacts only — not part of production runtime.
