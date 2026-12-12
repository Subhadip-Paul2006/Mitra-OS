# RAG Architecture

**Status: PROPOSED; documentation only; no RAG pipeline implemented.**
**Execution mode: documentation only.**

## Purpose

Define Retrieval-Augmented Generation for Mitra OS: the complete pipeline from source ingestion to evidence-validated generation.

## RAG pipeline

```
Source ingestion → Extraction → Normalization → Chunking → Indexing → Query understanding → Retrieval → Ranking → Context assembly → Generation → Evidence validation
```

## Supported future ingestion sources

- Markdown
- TXT
- PDF
- DOCX
- Local notes
- Project documentation
- Authorized web content
- Authorized Google Drive documents
- Previously synchronized connector information

Not every document requires embeddings. Keyword-first retrieval via FTS5 is the baseline.

## Chunking strategies evaluated

| Strategy | Description | Trade-off |
|----------|-------------|-----------|
| Fixed-size chunking | Split by character count | Simple, may break mid-sentence |
| Heading-aware chunking | Split by document headings | Preserves structure, variable sizes |
| Semantic chunking | Split by semantic boundaries | Better quality, higher complexity |
| Sliding-window chunking | Overlapping windows | Context continuity, more chunks |
| Metadata-aware retrieval | Include metadata with chunks | Better filtering, larger index |
| Parent-child document retrieval | Retrieve parent with child chunks | Context + detail, more storage |

## Retrieval and ranking

- Keyword search (FTS5) is the baseline.
- Semantic retrieval via embeddings is optional (ADR-0046).
- Ranking combines relevance score, freshness score, and source reliability.
- Context assembly respects token budgets (Phase 03 context layers).

## Evidence validation

Generated responses are validated against retrieved sources:

- Citations reference source documents.
- Claims are checked against source evidence.
- Hallucinated claims are flagged or removed.
- Source provenance is preserved.

## Mermaid RAG pipeline

```mermaid
flowchart TB
    Ingest[Source ingestion] --> Extract[Extraction]
    Extract --> Normalize[Normalization]
    Normalize --> Chunk[Chunking]
    Chunk --> Index[Indexing FTS5]
    Index --> Store[Store chunks + metadata]
    Query[User query] --> QUnderstand[Query understanding]
    QUnderstand --> Retrieve[Retrieval FTS5 / keyword]
    Retrieve --> Rank[Ranking relevance + freshness]
    Rank --> Assemble[Context assembly token budget]
    Assemble --> Generate[Generation]
    Generate --> Validate[Evidence validation]
    Validate --> Cite[Citations + provenance]
    Cite --> Out[Response to user]
    Store -.-> Retrieve
```

## Related

- [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) — retrieval mechanisms.
- [EMBEDDING_ARCHITECTURE.md](EMBEDDING_ARCHITECTURE.md) — optional embedding evaluation.
- [DATA_MODEL.md](DATA_MODEL.md) — document, document_chunk, embedding_reference schemas.
- [CONTEXT_INTEGRATION.md](CONTEXT_INTEGRATION.md) — RAG feeds context Layer 3.
- [CONNECTOR_KNOWLEDGE.md](CONNECTOR_KNOWLEDGE.md) — connector sources.
- [INTELLIGENCE_CACHING.md](../../intelligence/INTELLIGENCE_CACHING.md) — caching for RAG results.