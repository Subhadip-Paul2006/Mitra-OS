# Observability

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define future observability metrics for research. Distinguishes estimated values from measured values. Does not fabricate benchmarks.

## Future metrics

| Metric | Description | Type |
|--------|-------------|------|
| Search queries executed | Number of search queries | Measured |
| Pages retrieved | Number of pages successfully retrieved | Measured |
| Retrieval success rate | Successful retrievals / total attempts | Measured |
| Extraction success rate | Successful extractions / total attempts | Measured |
| Citation verification rate | Verified citations / total citations | Measured |
| Unsupported claim rate | Unsupported claims / total claims | Measured |
| Source duplication rate | Duplicate sources / total sources | Measured |
| Browser failure rate | Browser failures / total sessions | Measured |
| Research completion rate | Completed / total research tasks | Measured |
| Average research latency | Average time to complete | Measured |
| Token usage | Tokens consumed by model calls | Measured |
| Cache utilization | Cache hits / total retrievals | Measured |
| Peak RAM | Peak memory usage | Estimated |
| Network bandwidth | Network usage | Estimated |
| Cancellation latency | Time to cancel after request | Measured |
| Research budget utilization | Budget used / budget allocated | Measured |

## Estimated vs measured

- Estimated values are projections, not measurements; clearly labeled.
- Measured values come from actual runtime instrumentation (future).
- No benchmarks are asserted as validated; all resource budgets UNBENCHMARKED.

## Documentation-only boundary

No observability collector, metrics exporter, or dashboard exists. All behavior is conceptual guidance inside Markdown only. No metrics are collected.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem (Research Observability component).
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budget tracking.
