# Personal Agent Model

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define a conceptual personal-agent model inspired by proactive assistants, designed independently for Mitra. No feature parity with any proprietary product is claimed.

## Agent definition fields

| Field | Meaning |
|-------|---------|
| Agent identity | Stable unique ID and user-visible name |
| Assigned objective | Plain-language goal set by the user |
| Allowed tools | Explicit tool allowlist; empty by default |
| Allowed data sources | Explicit data sources the agent may observe |
| Execution schedule | Observation cadence and active hours |
| Memory scope | Workspace partition the agent may read and write |
| Resource budget | CPU, RAM, concurrency, and token ceilings |
| Notification preferences | Channel, priority, and quiet-hours behavior |
| Approval policy | Which approval level applies per action kind |
| Audit history | Append-only record of observations and actions |
| Revocation | User can pause or revoke at any time |

## Example agents

| Agent | Objective | Notes |
|-------|-----------|-------|
| Job-search assistant | Track authorized job sources | Read-only monitoring, Level 1 |
| Research assistant | Watch authorized sources for changes | Builds on Phase 07 evidence rules |
| Study assistant | Prepare summaries before deadlines | Memory-scoped, local-first |
| Calendar assistant | Suggest preparation for meetings | Recommendation only by default |
| Coding-project monitor | Watch a repository for release notes | No code execution without approval |
| Personal organization assistant | Surface upcoming tasks | Suggestion only |

## Invariants

- An agent with no allowed tools can only observe and recommend.
- Memory scope cannot cross into another agent's partition without explicit user action.
- Revocation takes effect immediately and halts further observation cycles.

## Cross-references

- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — agent lifecycle.
- [AGENT_DELEGATION.md](AGENT_DELEGATION.md) — delegation rules.
- [MEMORY_AND_PERSONALIZATION.md](MEMORY_AND_PERSONALIZATION.md) — memory scopes.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval policy.