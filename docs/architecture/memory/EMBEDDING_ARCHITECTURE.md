# Embedding Architecture

**Status: PROPOSED; documentation only; no models downloaded, no embeddings implemented.**
**Execution mode: documentation only.**

## Purpose

Evaluate suitable embedding technologies for optional semantic retrieval. Embeddings are optional (ADR-0046); keyword-first retrieval via FTS5 is the baseline. No models are downloaded in Phase 04.

## Embedding candidates evaluated

| Candidate | Model size | Dimensions | Languages | Windows | CPU | RAM | License | Privacy | Free-tier | Retrieval |
|-----------|------------|------------|-----------|---------|-----|-----|---------|---------|-----------|-----------|
| EmbeddingGemma | Small | 768 | Multilingual | Yes | CPU | ~200 MB | Gemma terms | Local | Free | Semantic |
| ONNX-compatible | Varies | Varies | Varies | Yes | CPU | Model-dependent | Varies | Local | Varies | Semantic |
| Sentence-transformers | Varies | 384–1024 | Multilingual | Yes | CPU | Model-dependent | Varies | Local | Varies | Semantic |
| Free hosted service | N/A | Varies | Varies | N/A | N/A | Minimal | Service terms | Data leaves device | Limited | Semantic |

All candidate data above is preliminary research from public documentation; all claims are UNVERIFIED until measured on target hardware.

## Candidate details

### EmbeddingGemma

- **Model size:** Small (UNVERIFIED)
- **Embedding dimensions:** 768 (UNVERIFIED)
- **Supported languages:** Multilingual (UNVERIFIED)
- **Windows compatibility:** Yes (UNVERIFIED)
- **CPU requirements:** CPU inference (UNVERIFIED)
- **RAM requirements:** ~200 MB estimated (UNVERIFIED)
- **Licensing:** Gemma terms (UNVERIFIED)
- **Privacy implications:** Local inference, data stays on device
- **Free-tier limitations:** None for local use
- **Retrieval suitability:** Semantic similarity (UNVERIFIED)

### ONNX-compatible embedding models

- **Model size:** Varies by model (UNVERIFIED)
- **Embedding dimensions:** Varies by model (UNVERIFIED)
- **Supported languages:** Varies by model (UNVERIFIED)
- **Windows compatibility:** Yes via ONNX Runtime (UNVERIFIED)
- **CPU requirements:** CPU inference (UNVERIFIED)
- **RAM requirements:** Model-dependent (UNVERIFIED)
- **Licensing:** Model-dependent (UNVERIFIED)
- **Privacy implications:** Local inference
- **Free-tier limitations:** None for local use
- **Retrieval suitability:** Semantic similarity (UNVERIFIED)

### Sentence-transformer model families

- **Model size:** Varies (384–1024 dimensions common) (UNVERIFIED)
- **Embedding dimensions:** 384–1024 (UNVERIFIED)
- **Supported languages:** Multilingual options available (UNVERIFIED)
- **Windows compatibility:** Yes (UNVERIFIED)
- **CPU requirements:** CPU inference (UNVERIFIED)
- **RAM requirements:** Model-dependent (UNVERIFIED)
- **Licensing:** Model-dependent (UNVERIFIED)
- **Privacy implications:** Local inference
- **Free-tier limitations:** None for local use
- **Retrieval suitability:** Semantic similarity (UNVERIFIED)

## 4 GB profile recommendation

For the 4 GB RAM profile: keyword-first retrieval with optional embeddings rather than requiring vector search. Embedding models are loaded on-demand (lazy initialization), not permanently resident.

## Model versioning and re-indexing

- Each embedding reference stores model name, version, and dimensions.
- Changing the embedding model requires re-indexing all embedded content.
- Incompatible embedding spaces require explicit migration strategy; do not mix incompatible spaces without migration.
- Old indexes are retained until re-indexing is complete.

## Do not

- Do not download models during Phase 04.
- Do not assume every document requires embeddings.
- Do not mix incompatible embedding spaces without explicit migration.
- Do not use hosted embedding services (violates zero cost and local-first).

## Related

- [ADR-0046](../../../decisions/ADR-0046.md) — optional embeddings decision.
- [ADR-0044](../../../decisions/ADR-0044.md) — FTS5 keyword-first retrieval.
- [ADR-0045](../../../decisions/ADR-0045.md) — optional hybrid retrieval.
- [DATA_MODEL.md](DATA_MODEL.md) — embedding_reference schema.
- [RAG_ARCHITECTURE.md](RAG_ARCHITECTURE.md) — RAG pipeline.