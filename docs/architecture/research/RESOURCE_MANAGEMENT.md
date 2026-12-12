# Resource Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define resource profiles for research: Ultra Lite (4 GB), Balanced (8 GB), Performance (16 GB+). All resource budgets UNBENCHMARKED.

## Resource profiles

| Profile | RAM | Strategy |
|---------|-----|----------|
| Ultra Lite | 4 GB | HTTP-first retrieval; lazy browser activation; no persistent browser process |
| Balanced | 8 GB | Moderate concurrent fetches; conditional browser use |
| Performance | 16 GB+ | Higher concurrency; larger caches; more browser sessions |

## Resource optimization considerations

| Factor | Consideration |
|--------|---------------|
| HTTP-first retrieval | Prefer native HTTP over browser automation |
| Lazy browser activation | Browser started only when needed |
| Browser subprocess overhead | Bound per-session RAM/CPU |
| Page size limits | Configurable max bytes per page |
| Concurrent fetch limits | Bound concurrent HTTP requests |
| Extraction memory | Bound extraction working memory |
| PDF parsing memory | Bound PDF parser memory |
| Source cache size | Bound source cache with TTL |
| Research worker isolation | Isolate research tasks |
| Context compression | Compress context for long tasks |
| Incremental report generation | Generate report incrementally |

## Browser process policy

Do not keep a full browser process permanently running unless justified. Browser sessions are temporary and cleaned up after each research task.

## Documentation-only boundary

No resource manager, admission controller, or resource monitor exists. All behavior is conceptual guidance inside Markdown only. No resources are tracked.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — per-profile budgets.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — resource admission.
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — browser session limits.
