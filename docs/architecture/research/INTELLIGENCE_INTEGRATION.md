# Intelligence Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate research with Phase 03 intelligence (model gateway and quota management). Uses existing model gateway and quota manager; does not create a second independent AI provider infrastructure. No unauthorized paid inference.

## Specialized model roles

| Role | Purpose | Model type |
|------|---------|------------|
| Query planning | Generate research queries from objectives | Reasoning model |
| Search result filtering | Filter search results by relevance | Classification model |
| Document classification | Classify document type and content | Classification model |
| Evidence extraction | Extract claims from documents | Extraction model |
| Contradiction analysis | Detect conflicting claims | Reasoning model |
| Synthesis | Combine verified evidence into findings | Reasoning model |
| Report writing | Write research reports | Generation model |
| Final verification | Verify citations and claims | Verification model |

## Model gateway usage

- All model calls routed through the existing Phase 03 model gateway.
- Quota admission handled by the existing quota manager.
- Deterministic validation performed before using expensive reasoning models.
- Bounded model calls and context budgets per research task.
- No unauthorized paid inference; fail closed when free-tier unavailable.

## Integration boundary

```mermaid
flowchart LR
    RS[Mitra Research]
    MG[Model Gateway Phase 03]
    QM[Quota Manager Phase 03]

    RS -->|bounded model calls| MG
    MG -->|quota admission| QM
    QM -->|fail closed when exhausted| RS
```

## Deterministic validation

- Deterministic checks (citation existence, link integrity, source matching) performed before model-based verification.
- Model output treated as candidate, not evidence.
- Expensive reasoning models used only after deterministic validation passes.

## Context budgets

- Context budget allocated per research task.
- Context compression used for long research tasks.
- Incremental report generation to avoid full-context rebuild.

## Documentation-only boundary

No model gateway integration, quota admission, or context budget manager exists. All behavior is conceptual guidance inside Markdown only. No model calls are made.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RESEARCH_PLANNING.md](RESEARCH_PLANNING.md) — research planner uses model roles.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence validation.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation verification.
- [RESEARCH_BUDGETS.md](RESEARCH_BUDGETS.md) — token budgets.
