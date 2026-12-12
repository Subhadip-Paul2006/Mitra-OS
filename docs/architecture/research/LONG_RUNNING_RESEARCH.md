# Long-Running Research

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design research execution across extended sessions. Supports task persistence, checkpoints, progress reporting, pause/resume/cancellation, partial results, resource admission, failure recovery, source deduplication, and budget enforcement.

## Research lifecycle and recovery

```mermaid
stateDiagram-v2
    [*] --> Admitted
    Admitted --> Planning : budget allocated
    Planning --> Retrieving : plan approved
    Retrieving --> Extracting : sources retrieved
    Extracting --> Validating : content extracted
    Validating --> Analyzing : evidence admitted
    Analyzing --> Synthesizing : claims validated
    Synthesizing --> Reporting : synthesis complete
    Reporting --> Complete : report delivered
    Reporting --> Partial : budget exhausted / user cancellation
    Complete --> [*] : archived
    Partial --> [*] : archived
    Retrieving --> Paused : user pause
    Paused --> Retrieving : resume
    Paused --> Cancelled : user cancellation
    Extracting --> Error : extraction failure
    Error --> Retrying : within retry budget
    Error --> Failed : retry exhausted
    Retrying --> Retrieving : retry
    Failed --> Partial : partial results available
```

## Persistence and checkpoints

- Research task state persisted via the Tasks subsystem (Phase 02).
- Checkpoints emitted at: plan approved, each source retrieved, each evidence admitted, each contradiction detected, synthesis started, report delivered.
- Checkpoints enable resume after interruption.

## Pause / resume / cancellation

- User may pause a research task at any checkpoint.
- Paused tasks resume from last checkpoint on user request.
- Cancellation aborts in-flight operations; partial results preserved.

## Behavior under interruption

| Scenario | Behavior |
|----------|----------|
| Windows sleeps | Task pauses; resume on wake if session intact |
| User logs out | Task pauses; resume on next login |
| Mitra exits | Checkpoint persisted; resume on restart |
| Internet disconnects | Retrieval pauses; queue mutations; resume on restore |
| Research quota exhausted | Partial report produced; user notified |
| Provider fails | Failover to next eligible provider; continue |
| Browser crashes | Crash treated as extraction failure; partial results preserved |
| Source unavailable | Source marked inaccessible; continue with remaining sources |

## Does not claim operation while powered off

Research does not continue while the computer is powered off unless an independent always-on runtime is explicitly configured.

## Source deduplication

- Sources deduplicated by canonical URL and content hash.
- Repeated retrieval of same source avoided within a research task.

## Budget enforcement

- Research supervisor enforces all budgets (time, token, retrieval, depth, concurrent tasks).
- Budget exhaustion triggers partial report, not silent failure.

## Documentation-only boundary

No research supervisor, checkpoint store, or task persistence manager exists. All behavior is conceptual guidance inside Markdown only. No tasks are persisted.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — research task lifecycle.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budgets and stopping.
- [RESEARCH_MEMORY.md](RESEARCH_MEMORY.md) — Phase 04 memory integration.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource admission.
