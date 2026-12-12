# Research Memory

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Integrate research with Phase 04 memory. Define storage boundaries for research tasks, sources, evidence, and summaries. Separates temporary retrieval cache, research working memory, persistent source catalog, and user-approved semantic memory. Does not automatically convert every retrieved web claim into trusted user memory.

## Storage boundaries

| Storage | Contents | Retention | Access control |
|---------|----------|-----------|----------------|
| Temporary retrieval cache | Retrieved pages, extraction results | Short-term TTL | Research task only |
| Research working memory | Active research task state, checkpoints | Task lifetime | Research task owner |
| Persistent source catalog | Source registry entries, content hashes | Long-term | User-approved |
| User-approved semantic memory | Research summaries retained as long-term knowledge | Indefinite (user-controlled) | User permission |

## Research memory flow

```mermaid
flowchart TB
    subgraph Research [Research task]
        RT[Research task state]
        CK[Checkpoints]
        ES[Evidence records]
        SR[Source registry]
    end

    subgraph Memory [Phase 04 Memory]
        TC[Temporary cache]
        WM[Working memory]
        SC[Source catalog]
        SM[Semantic memory]
    end

    RT -->|temporary| TC
    RT -->|checkpoints| WM
    ES -->|catalog| SC
    SC -->|user-approved| SM
    SR --> SC
    CK -->|resume on restart| WM
```

## Retention, provenance, deletion, access control

- **Retention**: Temporary cache expires by TTL; working memory lasts task lifetime; source catalog long-term; semantic memory user-controlled.
- **Provenance**: Every research memory entry records source ID, retrieval timestamp, content hash.
- **Deletion**: User can delete research memory entries; revocation of connector access propagates to related research memory (per Phase 06).
- **Access control**: Research memory isolated per user/account; no cross-account leakage.

## Privacy boundaries

- No automatic conversion of web claims into trusted user memory.
- User must explicitly approve retention of research summaries as long-term memory.
- Sensitive research queries not logged to ordinary logs.
- Research cache excludes credentials.

## Documentation-only boundary

No research memory adapter, source catalog, or semantic memory integration exists. All behavior is conceptual guidance inside Markdown only. No memory writes occur.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence store.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [INTELLIGENCE_INTEGRATION.md](INTELLIGENCE_INTEGRATION.md) — Phase 03 integration.
- [LONG_RUNNING_RESEARCH.md](LONG_RUNNING_RESEARCH.md) — checkpoints and persistence.
