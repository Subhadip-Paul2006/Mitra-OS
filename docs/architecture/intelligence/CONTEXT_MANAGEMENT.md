# Context Management Architecture

**Status: PROPOSED; documentation only; no context engine implemented.**

## Purpose

A token-efficient context engine assembles context from multiple layers within token budgets, applying selection, ranking, estimation, truncation, summarization, deduplication, and sensitive-data filtering.

## Context layers

| Layer | Name | Contents |
|---|---|---|
| Layer 0 | Mandatory instructions | Essential system policies and safety requirements. Never removed during compression. |
| Layer 1 | Task context | The current request and immediate task constraints. |
| Layer 2 | Conversation context | Relevant recent conversation history. |
| Layer 3 | Retrieved context | Memories, documents, repository information, connector results. |
| Layer 4 | Specialized context | Task-specific policies, tools, and domain instructions. |
| Layer 5 | Extended reasoning context | Additional information loaded only when required. |

## Context assembly pipeline

```mermaid
flowchart TB
    Req[Request] --> L0[Layer 0: mandatory instructions]
    L0 --> L1[Layer 1: task context]
    L1 --> L2[Layer 2: conversation context]
    L2 --> L3[Layer 3: retrieved context]
    L3 --> L4[Layer 4: specialized context]
    L4 --> L5{Layer 5: extended reasoning?}
    L5 -- Yes --> L5X[Layer 5: extended context]
    L5 -- No --> Budget[Token budget check]
    L5X --> Budget
    Budget -->|over budget| Compress[Compress / truncate / summarize]
    Budget -->|within| Prepared[Prepared context]
    Compress --> Prepared
    L0 -.->|never removed| Safety[Safety instructions preserved]
```

- Layer 0 safety instructions are never removed during compression.
- Summaries are not exact replacements for source evidence.
- Sensitive-data filtering redacts credentials, personal, and medical data per classification.

## Design operations

- Context selection — choose relevant layers per routing profile.
- Relevance ranking — rank retrieved items by relevance to the request.
- Token estimation — estimate tokens per layer before assembly.
- Context budgets — per-layer and total token caps.
- Conversation truncation — drop oldest turns when over budget.
- Conversation summarization — summarize older turns (summaries are not exact replacements for source evidence).
- Duplicate removal — remove repeated content.
- Retrieval-based context — fetch only relevant documents, not full documents.
- Structured compression — compress while preserving schema and key facts.
- Tool-result compression — compress tool outputs before inclusion.
- Long-document chunking — chunk long documents; cite sources.
- Source provenance — track where each context item came from.
- Context freshness — prefer recent, relevant information.
- Sensitive-data filtering — redact credentials, personal, and medical data per classification.

## Invariants

- Do not remove essential safety instructions (Layer 0) during compression.
- Do not treat summaries as exact replacements for source evidence.
- Preserve important user constraints and unresolved decisions.
- Define provider-specific context adaptation (different providers have different context windows).

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — context preparation is gateway responsibility #4.
- [TOKEN_OPTIMIZATION.md](TOKEN_OPTIMIZATION.md) — compression reduces token consumption.
- [INTELLIGENCE_CACHING.md](INTELLIGENCE_CACHING.md) — cached retrieval results.
- [AI_SECURITY.md](AI_SECURITY.md) — sensitive-data filtering.
