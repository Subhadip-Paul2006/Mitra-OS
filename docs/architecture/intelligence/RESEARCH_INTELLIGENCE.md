# Research Intelligence Architecture

**Status: PROPOSED; documentation only; no research pipeline implemented.**

## Purpose

The intelligence layer for future Mitra Research separates query planning, search, retrieval, extraction, validation, ranking, synthesis, and citation. An AI model does not inherently provide verified web access.

## Research intelligence pipeline

```mermaid
flowchart TB
    Q[Query] --> QP[Query planning]
    QP --> SSD[Search & source discovery]
    SSD --> BR[Browser retrieval]
    BR --> DE[Document extraction]
    DE --> EV[Evidence validation]
    EV --> SR[Source ranking]
    SR --> RS[Research synthesis]
    RS --> CG[Citation generation]
    QP --> MQP[Fast query decomposition]
    RS --> LTDA[Long-document analysis]
    RS --> CSC[Cross-source comparison]
    CG --> FRG[Final report generation]
    EV --> CV[Citation validation against retrieved sources]
```

- An AI model does not inherently provide verified web access.
- Require citation validation against retrieved source evidence.
- Only intelligence-side contracts are defined; no browser architecture is implemented.

## Model selection by stage

- Fast query decomposition: small, fast model.
- Technical reasoning: reasoning-capable model.
- Long-document analysis: large-context model.
- Cross-source comparison: synthesis-capable model.
- Evidence synthesis: research-capable model.
- Final report generation: balanced, citation-aware model.

## Integration boundaries (future only)

- Obscura browser — not implemented in this phase.
- Native HTTP retrieval — not implemented.
- Existing browser fallback — not implemented.
- YouTube — not implemented.
- Research repositories — not implemented.
- Academic search services — not implemented.

Only intelligence-side contracts are defined; no browser architecture is implemented.

## Citation validation

Require citation validation against retrieved source evidence. A model claim must be traceable to a retrieved source before presentation.

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — research requests route through the gateway.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — research profile routing.
- [AI_SECURITY.md](AI_SECURITY.md) — indirect prompt injection from websites.
