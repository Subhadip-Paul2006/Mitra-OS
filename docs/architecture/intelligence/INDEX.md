# Phase 03 AI Intelligence Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

This directory documents the proposed AI intelligence architecture for Mitra OS: a provider-independent intelligence gateway, deterministic-first execution, multi-model routing, credential management, free-tier quota enforcement, provider resilience, context management, token optimization, caching, structured outputs, multi-agent boundaries, optional local inference, research intelligence, medical intelligence, AI security, observability, and execution scenarios.

## How to read

- Start with [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) for the unified gateway and its contracts.
- Read [DETERMINISTIC_EXECUTION.md](DETERMINISTIC_EXECUTION.md) for the intent classification that keeps AI off deterministic tasks.
- Read [PROVIDER_ARCHITECTURE.md](PROVIDER_ARCHITECTURE.md) and [MODEL_CAPABILITY_REGISTRY.md](MODEL_CAPABILITY_REGISTRY.md) for provider and model research.
- Read [MODEL_ROUTING.md](MODEL_ROUTING.md), [SPECIALIZED_ROUTING.md](SPECIALIZED_ROUTING.md), [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md), and [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) for routing, credential, and free-tier governance.
- Read [CONTEXT_MANAGEMENT.md](CONTEXT_MANAGEMENT.md), [TOKEN_OPTIMIZATION.md](TOKEN_OPTIMIZATION.md), and [INTELLIGENCE_CACHING.md](INTELLIGENCE_CACHING.md) for context and token economy.
- Read [STRUCTURED_OUTPUTS.md](STRUCTURED_OUTPUTS.md), [MULTI_AGENT_INTELLIGENCE.md](MULTI_AGENT_INTELLIGENCE.md), [LOCAL_INFERENCE.md](LOCAL_INFERENCE.md), [RESEARCH_INTELLIGENCE.md](RESEARCH_INTELLIGENCE.md), [MEDICAL_INTELLIGENCE.md](MEDICAL_INTELLIGENCE.md), [AI_SECURITY.md](AI_SECURITY.md), and [INTELLIGENCE_OBSERVABILITY.md](INTELLIGENCE_OBSERVABILITY.md) for specialized pathways.
- Read [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) for end-to-end scenarios A–L.
- Read [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) for requirement IDs and [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) for the future implementation contract.

## Companion documents

- [Provider registry](../../../registry/providers.toml) — machine-readable provider candidates (all PLANNED; free-tier UNVERIFIED).
- [ADRs](../../decisions/INDEX.md) — architecture decision records; Phase 03 ADRs are PROPOSED.
- [Visual index](../visuals/phase-03/INDEX.md) — Mermaid diagrams and Archify artifacts.
- [Requirements matrix](../../requirements/) — requirement traceability.
- [Phase 03 handover](../../handovers/PHASE_03_HANDOVER.md) — final status and outstanding decisions.

## Boundaries

Every component described here is a proposed contract, not implemented code. The system must fail closed when free-tier eligibility cannot be established, must never silently switch to paid inference, and must treat model responses as untrusted data. Local-first, zero-cost, and 4 GB constraints from the [engineering constitution](../../../AGENTS.md) apply throughout.
