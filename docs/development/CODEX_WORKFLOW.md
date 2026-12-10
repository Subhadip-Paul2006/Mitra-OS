# Codex documentation workflow

Read root and scoped AGENTS.md, [current phase](../roadmap/CURRENT_PHASE.md) and only the relevant skill. Query a fresh Graphify graph for repository exploration, then verify exact source. During the documentation-only boundary, update requirements, architecture, ADRs, registries and diagrams; do not implement application features or add runtime dependencies. Run link, TOML, JSON, Mermaid and relevant existing foundation checks before reporting evidence.

```mermaid
flowchart LR
    Owner[Owner request] --> Scope[Read phase and instructions]
    Scope --> Graph[Graphify query]
    Graph --> Source[Verify exact source]
    Source --> Draft[Edit owned documents]
    Draft --> Review[Consistency and security review]
    Review --> Validate[Validate docs and diagrams]
    Validate --> Handover[Record evidence and open decisions]
```

Eight project roles exist for explicit independent delegation. Assign non-overlapping files; no role can override owner authorization or the execution boundary. Hooks are advisory; see [hook details](HOOKS.md). Graphify, Archify and Mermaid have separate purposes in [the architecture workflow](ARCHIFY_WORKFLOW.md).
