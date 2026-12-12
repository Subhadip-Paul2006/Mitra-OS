# Content Extraction

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design content extraction pipelines for HTML pages, Markdown, plain text, JSON, XML, PDF, DOCX, tables, images, and video metadata. Does not silently present incomplete extraction as complete.

## Supported formats

| Format | Extraction method | Notes |
|--------|------------------|-------|
| HTML | HTML parsing; readability extraction; boilerplate removal | Main research format |
| Markdown | Direct parsing; metadata extraction | Preferred when available |
| Plain text | Direct read; encoding detection | |
| JSON | Structured parse; schema validation | API responses |
| XML | XML parse; namespace handling | Sitemaps, feeds |
| PDF | PDF parsing; page-level extraction | Page numbers preserved |
| DOCX | Document parsing; section extraction | |
| Tables | Table extraction; row/column structure | From HTML/PDF/DOCX |
| Images | OCR as conditional fallback | Only when justified |
| Image-heavy documents | OCR + layout analysis | Conditional; resource-bound |
| Video metadata | Metadata only; no video playback | Authorized transcripts only |
| Authorized transcripts | Transcript text | YouTube etc.; authorized access only |

## Extraction pipeline

```mermaid
flowchart TB
    Raw[Raw retrieved content] --> Detect[Content type detection]
    Detect --> Encoding[Encoding detection / validation]
    Encoding --> Lang[Language identification]
    Lang --> Parse[Format-specific parsing]
    Parse --> Boilerplate[Boilerplate removal / readability]
    Boilerplate --> Struct[Structured data extraction]
    Struct --> Provenance[Extraction provenance recorded]
    Provenance --> Store[Evidence store / source registry]
    Parse -->|Unsupported| Unsupported[Unsupported format]
    Unsupported --> Decline[Decline extraction; report to user]
```

## Extraction provenance fields

| Field | Description |
|-------|-------------|
| Source ID | Reference to source registry entry |
| Content hash | Hash of original content |
| Character encoding | Detected/validated encoding |
| Language | Identified language |
| Truncation markers | Where content was truncated |
| Extraction errors | Errors encountered during extraction |
| Unsupported formats | Formats not supported |
| Source offsets | Byte/character offsets in original |
| Page numbers | Page numbers for paginated documents |
| Section identifiers | Section IDs within document |
| Retrieval timestamp | When content was retrieved |

## Document processing architecture

```mermaid
flowchart TB
    subgraph In [Input]
        HTML[HTML pages]
        MD[Markdown]
        TXT[Plain text]
        JSON[JSON]
        XML[XML]
        PDF[PDF documents]
        DOCX[DOCX documents]
    end

    subgraph EX [Extraction]
        Det[Content type detection]
        Enc[Encoding / language]
        Parse[Format parser]
        Struct[Structure extraction]
    end

    subgraph PV [Provenance]
        Prov[Extraction provenance]
        Hash[Content hash]
        Offset[Source offsets]
    end

    subgraph Out [Output]
        Text[Extracted text]
        Table[Extracted tables]
        Meta[Metadata]
        Err[Extraction errors]
    end

    HTML --> Det
    MD --> Det
    TXT --> Det
    JSON --> Det
    XML --> Det
    PDF --> Det
    DOCX --> Det
    Det --> Enc
    Enc --> Parse
    Parse --> Struct
    Struct --> Prov
    Prov --> Hash
    Hash --> Offset
    Offset --> Text
    Offset --> Table
    Offset --> Meta
    Parse -->|Error| Err
```

## OCR and image handling

- OCR used only as a conditional fallback for image-heavy documents.
- OCR resource-bound; not run by default.
- Image extraction does not automatically execute image content.
- Video: metadata only; no video playback; authorized transcripts only.

## Quality guarantees

- Incomplete extraction is marked incomplete; not presented as complete.
- Extraction errors recorded per source.
- Unsupported formats reported to user.
- Source offsets and page numbers preserved for citation.

## Documentation-only boundary

No content extractor, document parser, OCR engine, or provenance recorder exists. All behavior is conceptual guidance inside Markdown only. No files are parsed; no documents are processed.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — retrieval feeds extraction.
- [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) — source registry.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence store.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — source quality.
