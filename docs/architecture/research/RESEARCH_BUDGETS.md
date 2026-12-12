# Research Budgets

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define bounded budgets for research and stopping conditions. All limits configurable; no benchmark-derived defaults invented. All resource budgets UNBENCHMARKED.

## Bounded budgets

| Budget | Description | Configurable |
|--------|-------------|--------------|
| Search queries | Maximum queries per research task | Yes |
| Retrieved pages | Maximum pages retrieved | Yes |
| Browser sessions | Maximum browser sessions per task | Yes |
| Token consumption | Maximum tokens for model calls | Yes |
| Execution duration | Maximum time per research task | Yes |
| Document size | Maximum bytes per document | Yes |
| Storage | Maximum storage for research artifacts | Yes |
| Concurrent tasks | Maximum simultaneous research tasks | Yes |
| Retry attempts | Maximum retries per failed operation | Yes |
| Research depth | Maximum planner recursion depth | Yes |

## Stopping conditions

| Condition | Meaning | Output |
|-----------|---------|--------|
| Evidence sufficient | Research objective supported by evidence | Complete report |
| Budget exhausted | A budget limit reached | Partial report |
| User cancellation | User cancelled the task | Cancelled; partial results |
| Permission required | High-impact action needs approval | Paused awaiting approval |
| Sources unavailable | All sources inaccessible | Partial report with inaccessible sources noted |
| Contradictions unresolved | Conflicting evidence not resolvable | Report with uncertainty noted |
| Research objective completed | Objective fully addressed | Complete report |

## Partial reports

When a research task stops before completion:
- Produce a partial report clearly marked as partial.
- Include evidence gathered so far.
- Note which sources were inaccessible.
- Note which contradictions remain unresolved.
- Do not pretend the investigation is complete.
- Include stopping reason and remaining work.

## Documentation-only boundary

No budget enforcer or stopping-condition engine exists. All behavior is conceptual guidance inside Markdown only. No budgets are tracked.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — budget admission.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — per-profile budgets.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — budget enforcement.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource profiles.
