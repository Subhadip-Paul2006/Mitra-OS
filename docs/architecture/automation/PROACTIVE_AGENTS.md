# Proactive Agents

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a bounded proactive agent system. Separate observation, interpretation, recommendation, authorization, execution, and verification. A model recommendation must never automatically become an authorized action.

## Agent lifecycle

```mermaid
stateDiagram-v2
    [*] --> DEFINED : user defines agent
    DEFINED --> SUPERVISED : supervisor admits agent
    SUPERVISED --> OBSERVING : observation cycle starts
    OBSERVING --> INTERPRETING : authorized context read
    INTERPRETING --> RECOMMENDING : candidate action formed
    RECOMMENDING --> AWAITING_APPROVAL : approval required
    RECOMMENDING --> EXECUTING_L1 : standing authorization covers action
    AWAITING_APPROVAL --> EXECUTING : user approves
    AWAITING_APPROVAL --> OBSERVING : user denies or defers
    EXECUTING --> VERIFYING : action attempted
    EXECUTING_L1 --> VERIFYING : action attempted
    VERIFYING --> OBSERVING : verified within budget
    VERIFYING --> PAUSED : budget exhausted or anomaly
    PAUSED --> SUPERVISED : user resumes
    SUPERVISED --> REVOKED : user revokes agent
    REVOKED --> [*]
```

## Phases

| Phase | Responsibility | May mutate externals |
|-------|---------------|----------------------|
| Observation | Read authorized context only | No |
| Interpretation | Form a candidate based on profile goals | No |
| Recommendation | Present a suggestion with rationale | No |
| Authorization | User or standing authorization decides | No |
| Execution | Run the approved action under budget | Yes, bounded |
| Verification | Check the outcome against intent | No |

## Supervision boundaries

- Proactive Agent Supervisor owns lifecycle, budgets, and pause.
- Every observation cycle is bounded by polling interval and token budget.
- Silence is never approval; an ignored recommendation expires.
- Emergency stop halts all agents immediately.

## Cross-references

- [PERSONAL_AGENT_MODEL.md](PERSONAL_AGENT_MODEL.md) — dedicated agent identity.
- [AGENT_DELEGATION.md](AGENT_DELEGATION.md) — delegation to child tasks.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — agent budgets.