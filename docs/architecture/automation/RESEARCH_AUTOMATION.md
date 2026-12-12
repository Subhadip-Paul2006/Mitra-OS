# Research Automation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate with Phase 07 research architecture. Scheduled research, conditional monitoring, source refresh, change detection, evidence validation, research summaries, source-based notifications, and checkpointing.

## Rules

- Research conclusions are not trusted as trigger facts; evidence thresholds must be met.
- Scheduled research is bounded by research budgets and stopping conditions.
- Change detection compares retrieved content against cached baselines, not model memory.
- Research loops have execution budgets; no unbounded browsing.

## Examples

| Example | Behavior |
|---------|----------|
| Monitor official release notes | Periodically fetch authorized pages; surface meaningful changes |
| Watch authorized job sources | Poll configured sources; notify on new matching postings |
| Check documented deadlines | Calendar-adjacent check against configured sources |
| Summarize new research sources | Extract and summarize on schedule with citations |

## Research automation diagram

```mermaid
sequenceDiagram
    participant User as User
    participant DS[Durable Scheduler]
    participant RGw[Research Gateway]
    participant RR[Retrieval Router]
    participant ES[Evidence Store]
    participant NM[Notification Manager]

    DS->>RGw: scheduled research trigger
    RGw->>RR: retrieve authorized sources
    RR-->>RGw: retrieved content
    RGw->>ES: validate evidence against baseline
    ES-->>RGw: change detected / no change
    alt meaningful change
        RGw->>NM: send summary notification
    else no change
        RGw-->>DS: no-op recorded
    end
```

## Cross-references

- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — scheduled research timing.
- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — research as a component boundary.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — research budgets.
- [OFFLINE_AUTOMATION.md](OFFLINE_AUTOMATION.md) — cached sources offline.