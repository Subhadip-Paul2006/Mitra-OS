# Loop Engineering

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Design bounded autonomous coding loops: Inspect → Plan → Edit → Test → Diagnose → Repair → Retest → Review → Report. Prevent endless edit/test cycles. Distinguish failure types.

## Coding loop

```mermaid
flowchart TB
    Inspect[Inspect repository] --> Plan[Plan implementation]
    Plan --> Edit[Apply controlled edits]
    Edit --> Test[Run builds and tests]
    Test --> Diagnose{Pass?}
    Diagnose -- Yes --> Review[Review diff]
    Diagnose -- No --> Repair{Repair budget?}
    Repair -- Yes --> Edit
    Repair -- No --> Escalate[Escalate to user]
    Review --> Report[Report results]
    Escalate --> Report
```

## Loop parameters

| Parameter | Ultra Lite | Balanced | Performance |
|-----------|------------|----------|-------------|
| Max iterations | 3 | 5 | 10 |
| Max repair attempts | 2 | 3 | 5 |
| Progress detection | Every iteration | Every iteration | Every iteration |
| Timeout per iteration | 60s | 300s | 600s |

All loop parameters UNBENCHMARKED.

## Failure classification

| Type | Description | Recovery |
|------|-------------|----------|
| Test failure | Tests fail after edit | Repair loop |
| Environment failure | Tool missing or misconfigured | User intervention |
| Dependency failure | Package missing or incompatible | User approval for install |
| Permission failure | Operation denied by gate | User approval |
| Tool failure | Build/test tool crashed | Alternative tool or user intervention |
| Model reasoning failure | Planner produced invalid plan | Re-plan with clarification |

## Progress detection

- Each iteration must make measurable progress (files changed, tests passing, etc.).
- No progress for N consecutive iterations: escalate to user.
- Progress measured by: lines changed, tests passing, build success.

## Repeated-failure detection

- Same failure occurring M times: classified as repeated failure.
- Repeated failure: stop repair loop, escalate to user.
- Prevents endless edit/test cycles.

## Budget exhaustion

- Max iterations reached: session marked PARTIAL or FAILED.
- Max repair attempts reached: escalate to user.
- Resource budget exhausted: session paused, user notified.

## Regression detection

- Tests that previously passed now fail: regression detected.
- Regression: rollback to last checkpoint, escalate to user.
- Regression recorded in audit log.

## Human escalation

- Escalation provides: failure type, context, suggested next steps.
- User can: approve repair, modify plan, cancel session, or accept partial results.
- Escalation does not automatically resume.

## Stop conditions

- Tests pass: success.
- Max iterations reached: stop with partial/failure.
- User cancellation: stop immediately.
- Repair budget exhausted: stop with escalation.
- Irreversible error: stop with failure.

## Partial completion

- Session can complete with some objectives unmet.
- Partial results preserved and visible to user.
- User can resume or abandon partial session.
- Partial completion recorded in audit log.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [BUILD_AND_TEST.md](BUILD_AND_TEST.md) — build and test orchestration.
- [FILE_EDITING.md](FILE_EDITING.md) — controlled editing.
- [DIFF_REVIEW.md](DIFF_REVIEW.md) — diff review.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — rollback on failure.

## Documentation-only boundary

No loop engineering exists. No bounded coding loops, failure classification, progress detection, or escalation is implemented. All concepts are proposed contracts inside Markdown only.
