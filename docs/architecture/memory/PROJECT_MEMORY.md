# Project Memory

**Status: PROPOSED; documentation only; no project memory implemented.**
**Execution mode: documentation only.**

## Purpose

Define persistent project context for future autonomous coding agents: repository identity, architecture decisions, requirements, development phase, known bugs, previous attempts, test results, coding conventions, blockers, checkpoints, and session handovers.

## Project memory fields

| Field | Description |
|-------|-------------|
| repository_id | Repository identity |
| architecture_decisions | Project ADRs and decisions |
| requirements | Project requirements |
| current_phase | Current development phase |
| known_bugs | Known bugs/issues |
| previous_attempts | Previous implementation attempts |
| test_results | Test results |
| coding_conventions | User-approved conventions |
| outstanding_blockers | Outstanding blockers |
| task_checkpoints | Task checkpoints |
| session_handovers | Session handover records |

## Interaction with repository-native instructions

Project memory interacts with repository-native instructions (AGENTS.md, CLAUDE.md, etc.) but does not replace them. Repository-native instructions remain authoritative for the repository. Project memory is supplementary context for the coding agent.

## Project memory vs source code

Old project memory is not automatically treated as more authoritative than current source code. When project memory conflicts with source code, source code wins; the conflict is flagged for user review.

## Mermaid project memory and coding-session recovery

```mermaid
sequenceDiagram
    participant U as User
    participant PM as Project memory
    participant RC[Repository-native instructions]
    participant CA[Coding agent]
    participant TC[Task checkpoint]
    U->>PM: request project context
    PM->>RC: read repository-native instructions
    RC-->>PM: AGENTS.md, CLAUDE.md
    PM->>TC: load latest checkpoint
    TC-->>PM: task state
    PM-->>CA: project context + checkpoint
    CA->>CA: implement changes
    CA->>TC: save checkpoint
    CA->>PM: update project memory
```

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — project_context, task_checkpoint schemas.
- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — project memory category.
- [CONTEXT_INTEGRATION.md](CONTEXT_INTEGRATION.md) — project memory feeds context Layer 3.
- [Graphify integration](../coding/GRAPHIFY_INTEGRATION.md) — development-time repository exploration (not end-user runtime).
