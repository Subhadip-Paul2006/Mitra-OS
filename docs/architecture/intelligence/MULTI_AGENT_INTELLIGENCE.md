# Multi-Agent Intelligence Orchestration

**Status: PROPOSED; documentation only; no agents implemented.**

## Purpose

Future specialized agents share the intelligence gateway. This document defines boundaries to prevent unbounded delegation, duplicate inference, unauthorized tool escalation, excessive parallelism, and context leakage.

## Candidate agents

General assistant, coding agent, research agent, connector agent, automation agent, Windows system agent, planning agent, verification agent, medical information agent.

## Per-agent definition

| Field | Description |
|---|---|
| Agent identity | Stable agent ID and role. |
| Task scope | What the agent may do. |
| Capability restrictions | Tools and models the agent may use. |
| Model preferences | Preferred models for this agent. |
| Token budgets | Max tokens per task and per day. |
| Execution deadlines | Max wall-clock time. |
| Delegation rules | Whether and to whom the agent may delegate. |
| Parent-child relationships | Supervision tree. |
| Cancellation propagation | How cancellation reaches children. |
| Shared versus isolated context | What context is shared vs agent-scoped. |
| Result validation | How outputs are validated. |

## Prevented behaviors

- Unlimited recursive delegation (maximum delegation depth is a configurable limit).
- Unbounded agent loops (max inference rounds per task).
- Duplicate inference requests (deduplicated via cache).
- Unauthorized tool escalation (permission gate blocks).
- Excessive parallelism (concurrent request limits).
- Context leakage between agents (isolated context by default).

## Policy

- Do not require multiple agents for simple requests.
- Maximum delegation depth and task budget are proposed configurable limits, not implemented constants.
- Agents share the gateway; each agent's inference is subject to quota, privacy, and routing policies.

## Multi-agent orchestration architecture

```mermaid
flowchart TB
    GW[Intelligence gateway] --> Agents[Specialized agents]
    Agents --> A1[General assistant]
    Agents --> A2[Coding agent]
    Agents --> A3[Research agent]
    Agents --> A4[Medical information agent]
    A1 --> GW
    A2 --> GW
    A3 --> GW
    A4 --> GW
    GW --> Quota[Quota manager]
    GW --> Cred[Credential store]
    Gate[Permission gate] -.->|authorize| A2
    Gate -.->|authorize| A4
```

## Agent delegation sequence

```mermaid
sequenceDiagram
    participant Parent as Parent agent
    participant GW as Gateway
    participant Child as Child agent
    participant Gate as Permission gate
    Parent->>GW: delegate task
    GW->>GW: check delegation depth (max configurable)
    GW->>Child: spawn child agent
    Child->>GW: request inference
    GW->>Gate: tool-call authorization
    Gate-->>Child: approve / deny
    Child-->>Parent: result
    Parent-->>GW: cancellation (propagates to children)
```

- Maximum delegation depth and task budget are proposed configurable limits.
- Do not require multiple agents for simple requests.
- Context isolated between agents by default.

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — shared gateway.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — token budgets per agent.
- [STRUCTURED_OUTPUTS.md](STRUCTURED_OUTPUTS.md) — result validation.
- [AI_SECURITY.md](AI_SECURITY.md) — unauthorized tool escalation.
