# Research Planning

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the research planner that transforms user questions into bounded research tasks. Distinguishes known facts, unknown facts, assumptions, hypotheses, required verification, and user-provided evidence. Avoids recursive research planning without a maximum depth.

## Research planning flowchart

```mermaid
flowchart TD
    Start[User research request] --> Extract[Extract objective]
    Extract --> Decompose[Decompose into subquestions]
    Decompose --> Classify[Classify each: known / unknown / assumption / hypothesis / verification needed]
    Classify --> Strategy[Select source strategy per profile]
    Strategy --> Queries[Generate search queries]
    Queries --> Budget[Allocate research budget]
    Budget --> Admit[Budget admission?]
    Admit -- No --> Reject[Return budget-exceeded to user]
    Admit -- Yes --> Execute[Execute research task]
    Execute --> Checkpoint[Progress checkpoint]
    Checkpoint --> Continue[Continue within budget?]
    Continue -- Yes --> Execute
    Continue -- No --> Partial[Produce partial report]
    Execute --> Terminate[Research termination: complete / exhausted / cancelled]
    Terminate --> Report[Deliver report or partial results]
```

## Research task lifecycle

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

## Subquestion dependency graph

```mermaid
graph TD
    Q0[Root research question] --> Q1[Subquestion 1]
    Q0 --> Q2[Subquestion 2]
    Q0 --> Q3[Subquestion 3]
    Q1 --> Q1a[Sub-subquestion 1.1]
    Q1 --> Q1b[Sub-subquestion 1.2]
    Q2 --> Q2a[Sub-subquestion 2.1]
    Q4[Contradiction check] -.-> Q1
    Q4 -.-> Q2
    Q4 -.-> Q3
    Q1a --> S[Synthesis]
    Q1b --> S
    Q2a --> S
    Q3 --> S
```

## Knowledge classification

| Category | Meaning | Handling |
|----------|---------|----------|
| Known fact | Verified against retrieved source | Cited; source provenance recorded |
| Unknown fact | Not yet verified | Marked unverified; queued for retrieval |
| Assumption | User-stated premise | Treated as input, not evidence |
| Hypothesis | Planner-generated claim | Requires verification before citation |
| Required verification | Claim needing source confirmation | Prioritized in retrieval |
| User-provided evidence | User-supplied source or quote | Accepted with provenance; not treated as independent verification |

## Budget admission decision tree

```mermaid
flowchart TD
    Req[Research request] --> BP[Budget profile selected]
    BP --> Q1[Time budget available?]
    Q1 -- No --> TD[Decline / reduce scope / defer]
    Q1 -- Yes --> Q2[Token budget available?]
    Q2 -- No --> TD
    Q2 -- Yes --> Q3[Retrieval budget available?]
    Q3 -- No --> TD
    Q3 -- Yes --> Q4[Concurrent task slot available?]
    Q4 -- No --> TD
    Q4 -- Yes --> A[Admit research task]
    A --> Execute[Execute with budget tracking]
    Execute --> B1[Budget exhausted?]
    B1 -- Yes --> P[Partial report]
    B1 -- No --> B2[User cancellation?]
    B2 -- Yes --> C[Cancelled]
    B2 -- No --> D[Complete]
```

## Maximum research depth

Recursive research planning (planner generating sub-research tasks) is bounded by a configurable maximum depth. Default maximum depth is not asserted as validated; each profile declares its own max depth (see RESEARCH_PROFILES.md). Depth counter increments per planner recursion level; at max depth, remaining subquestions are marked for manual follow-up.

## Progress checkpoints

Research tasks emit checkpoints at:
- Plan approved.
- Each source retrieved.
- Each evidence record admitted.
- Each contradiction detected.
- Synthesis started.
- Report delivered or partial produced.

Checkpoints are persisted via the Tasks subsystem (Phase 02) for long-running recovery.

## Documentation-only boundary

No research planner, budget admission controller, or task lifecycle manager exists. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PROFILES.md](RESEARCH_PROFILES.md) — research task classification.
- [SEARCH_PROVIDERS.md](SEARCH_PROVIDERS.md) — search provider abstraction.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — retrieval strategy hierarchy.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — budgets and stopping policies.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — persistence and recovery.
