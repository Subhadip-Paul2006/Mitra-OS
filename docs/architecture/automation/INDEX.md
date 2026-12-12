# Phase 08 Automation Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

This directory documents the proposed Mitra Automate subsystem: autonomous task execution, proactive automation, durable scheduling, trigger-based workflows, human-in-the-loop approvals, notifications, Windows background execution, offline automation, connector integration, research automation, memory personalization, voice automation, resource management, security and observability. All components remain unimplemented.

## Documents

1. [INDEX.md](INDEX.md) — directory index and navigation
2. [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified Mitra Automate subsystem, 21 components, subsystem boundaries
3. [AUTOMATION_TAXONOMY.md](AUTOMATION_TAXONOMY.md) — automation classes, authorization, triggers, scope, risk, budgets
4. [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — unified task lifecycle states and legal transitions
5. [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — durable scheduler architecture, recurrence, missed-run policy
6. [TIME_AND_RECURRENCE.md](TIME_AND_RECURRENCE.md) — recurrence models, time semantics, DST, calendar behavior
7. [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger engine, event admission, deduplication, cooldowns
8. [WORKFLOW_ORCHESTRATION.md](WORKFLOW_ORCHESTRATION.md) — multi-step workflows, DAG, state machine, checkpoints
9. [IDEMPOTENCY.md](IDEMPOTENCY.md) — execution guarantees, idempotency, retry, duplicate suppression
10. [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — bounded proactive agent system, lifecycle, supervision
11. [PERSONAL_AGENT_MODEL.md](PERSONAL_AGENT_MODEL.md) — dots-like personal agent model, dedicated agent identity
12. [AGENT_DELEGATION.md](AGENT_DELEGATION.md) — multi-agent workflows, delegation scope, budget inheritance
13. [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels, standing authorization, audit
14. [NOTIFICATION_SYSTEM.md](NOTIFICATION_SYSTEM.md) — Mitra Notify, channels, quiet hours, privacy
15. [WINDOWS_BACKGROUND_EXECUTION.md](WINDOWS_BACKGROUND_EXECUTION.md) — Windows background execution lifecycle
16. [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — SQLite persistence, checkpoints, recovery
17. [OFFLINE_AUTOMATION.md](OFFLINE_AUTOMATION.md) — offline automation behavior, queued actions
18. [CONNECTOR_INTEGRATION.md](CONNECTOR_INTEGRATION.md) — Phase 06 connector integration
19. [RESEARCH_AUTOMATION.md](RESEARCH_AUTOMATION.md) — Phase 07 research automation integration
20. [MEMORY_AND_PERSONALIZATION.md](MEMORY_AND_PERSONALIZATION.md) — Phase 04 memory integration
21. [VOICE_AUTOMATION.md](VOICE_AUTOMATION.md) — Phase 05 voice integration
22. [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — Ultra Lite / Balanced / Performance profiles
23. [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — threat model, controls, mitigation
24. [OBSERVABILITY.md](OBSERVABILITY.md) — metrics, audit, privacy-preserving logs
25. [AUTOMATION_MANAGEMENT_UX.md](AUTOMATION_MANAGEMENT_UX.md) — future management interfaces
26. [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — technology research, Windows Task Scheduler, services
27. [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) — end-to-end execution scenarios with Mermaid
28. [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) — MITRA-AUTO* requirement IDs mapped to docs
29. [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) — module boundaries, illustrative Rust interfaces

## Companion documents

- [ADRs](../../../decisions/) — Phase 08 ADRs (ADR-0095 onward, PROPOSED).
- [Visual index](../visuals/phase-08/INDEX.md) — Mermaid diagrams and Archify artifacts.
- [Phase 07 handover](../../handovers/PHASE_07_HANDOVER.md) — research architecture baseline that automation builds on.
- [Phase 02 runtime architecture](../../runtime/INDEX.md) — task lifecycle and cancellation foundation.
- [Phase 03 intelligence architecture](../../intelligence/INDEX.md) — model gateway and quota management.
- [Phase 04 memory architecture](../../memory/INDEX.md) — source catalog and semantic memory.
- [Phase 05 voice architecture](../../voice/INDEX.md) — voice interaction foundation.
- [Phase 06 connector architecture](../../connectors/INDEX.md) — connector lifecycle and registry.

## Boundaries

Every component described here is a proposed contract, not implemented code. The automation subsystem must:

- Treat LLM output as not an authorization basis; every consequential action traceable to explicit user intent.
- Never create automations from untrusted documents, websites or messages without authorization.
- Require bounded permissions for execution; explicit approval for high-impact operations.
- Enforce execution budgets on all loops; no unbounded autonomous execution.
- Distinguish task state from individual workflow-step state.
- Respect platform access restrictions; no CAPTCHA or MFA bypass; no unauthorized paid API usage.
- Never silently access browser credentials.
- Never automatically publish or submit externally.
- Respect quiet hours and privacy settings for notifications.
- Work in degraded mode when background execution is unavailable.
- Support global emergency cancellation and crash recovery.

Local-first, zero-cost, 4 GB constraints from the [engineering constitution](../../../AGENTS.md) apply throughout.

## Documentation-only boundary

No automation gateway, scheduler, trigger engine, workflow orchestrator, proactive agent, notification manager, or background worker exists. All interfaces are illustrative Rust trait sketches inside Markdown only. No scheduler implementation, no executable automation scripts, no real notifications, no connector actions, no live inference. All components explicitly marked UNIMPLEMENTED. All resource budgets UNBENCHMARKED. All provider/API claims UNVERIFIED.