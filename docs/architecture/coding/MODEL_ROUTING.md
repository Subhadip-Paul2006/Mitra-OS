# Model Routing

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Reuse Phase 03's unified AI gateway for model routing. Define task-specific routing for repository analysis, planning, code generation, test diagnosis, security review, and documentation generation. Evaluate local models, authorized cloud models, model capability requirements, context windows, latency, cost, structured output, fallback, and quota exhaustion. No separate provider credential system. No unauthorized paid inference.

## Task-specific routing

| Task | Model type | Capability requirements | Routing |
|------|-----------|------------------------|---------|
| Repository analysis | Local or authorized cloud | Large context, code understanding | Phase 03 gateway |
| Planning | Local or authorized cloud | Reasoning, structured output | Phase 03 gateway |
| Code generation | Local or authorized cloud | Code generation, syntax knowledge | Phase 03 gateway |
| Test diagnosis | Local or authorized cloud | Error analysis, debugging | Phase 03 gateway |
| Security review | Local or authorized cloud | Security pattern recognition | Phase 03 gateway |
| Documentation generation | Local or authorized cloud | Technical writing | Phase 03 gateway |

## Model capability requirements

| Capability | Required for | Notes |
|------------|--------------|-------|
| Structured output (JSON) | Planning, code generation | Required for machine-parseable results |
| Large context window | Repository analysis | Depends on repo size |
| Code understanding | Code generation, review | Language-specific |
| Function calling | Tool use | For controlled command execution |
| Low latency | Interactive coding | User-facing responses |
| Cost efficiency | Batch processing | Background tasks |

## Evaluation factors

| Factor | Consideration |
|--------|---------------|
| Local models | Privacy, offline, no cost; limited capability |
| Authorized cloud models | Capability, cost, quota; requires network |
| Context windows | Must fit repository context + task |
| Latency | Interactive vs batch |
| Cost | Per-token or per-request |
| Structured output | Required for automation |
| Fallback | Local model when cloud unavailable |
| Quota exhaustion | Graceful degradation |

## No separate credential system

- Model routing uses Phase 03's unified AI gateway.
- No new provider credentials created or stored.
- Existing Phase 03 credential management reused.
- No unauthorized paid inference.

## Quota exhaustion handling

- Quota exhausted: fall back to local model or degrade gracefully.
- User notified of quota exhaustion.
- No automatic paid API calls to bypass quota.
- Quota usage tracked and audited.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- docs/architecture/intelligence/INDEX.md — Phase 03 intelligence architecture.
- [CODING_TASK_PLANNING.md](CODING_TASK_PLANNING.md) — planning uses model routing.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No model router exists. No model routing, capability evaluation, or quota management is implemented. All concepts are proposed contracts inside Markdown only.
