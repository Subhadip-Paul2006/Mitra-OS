# Source Provenance

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design a source registry for research sources. Distinguishes publication date from retrieval date. Supports source deduplication and canonicalization. Does not assume two pages with the same title contain identical evidence.

## Source registry conceptual fields

| Field | Description |
|-------|-------------|
| Source ID | Globally unique source identity |
| Canonical URL | Canonicalized URL (deduplication key) |
| Original URL | URL as originally discovered |
| Redirect chain | List of URLs followed during redirects |
| Domain | Source domain |
| Title | Source title |
| Author or organization | Publishing entity |
| Publication date | Date content was published (distinct from retrieval) |
| Retrieval timestamp | When Mitra retrieved the content |
| Last modified timestamp | Server-reported last modified, if available |
| Content type | MIME type of content |
| Content hash | Hash of retrieved content for change detection |
| Retrieval method | HTTP / API / browser / connector |
| Source license | License terms, if declared |
| Access restrictions | Paywall, login, region, robots.txt |
| Extraction status | Pending / extracted / failed / unsupported |
| Citation locator | How to cite this source (section, page, line range) |
| Trust classification | Trust level assigned by source quality assessment |

## Publication vs retrieval date

- **Publication date**: when the source content was originally published.
- **Retrieval timestamp**: when Mitra retrieved the content.
- These are explicitly distinct; a recently retrieved page may contain outdated information.

## Source lifecycle

```mermaid
stateDiagram-v2
    [*] --> Discovered
    Discovered --> Registered : source registered
    Registered --> Retrieving : retrieval scheduled
    Retrieving --> Extracted : content extracted
    Retrieving --> Failed : retrieval failed
    Extracted --> TrustClassified : quality assessed
    TrustClassified --> Citable : trust classification complete
    Citable --> [*] : archived
    Failed --> Retrying : within retry budget
    Failed --> Unreachable : retry exhausted
    Retrying --> Retrieving : retry
    Unreachable --> [*] : marked inaccessible
    Citable --> Stale : freshness expired
    Stale --> Retrieving : re-retrieve on user request
```

## Source registry relationship diagram

```mermaid
erDiagram
    SOURCE ||--o{ EVIDENCE : "produces"
    SOURCE ||--o{ CITATION : "cited by"
    SOURCE ||--o{ REDIRECT : "has redirect"
    CLAIM }o--|| EVIDENCE : "supported by"
    EVIDENCE ||--|| SOURCE : "from"
```

## Source deduplication and canonicalization

- URLs canonicalized (remove tracking parameters, normalize scheme/host/path).
- Content hash used to detect duplicate content across different URLs.
- Two pages with the same title are not assumed identical; content hash and canonical URL govern deduplication.
- Redirect chain preserved for audit.

## Source access restrictions

| Restriction | Recording |
|-------------|-----------|
| Paywall | Marked; content not retrieved without authorization |
| Login required | Marked; authorized browser only |
| Region-blocked | Marked inaccessible |
| robots.txt disallow | Marked; not retrieved |
| Terms prohibit scraping | Marked; declined |

## Documentation-only boundary

No source registry, canonicalizer, or deduplication engine exists. All behavior is conceptual guidance inside Markdown only. No sources are registered or retrieved.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — retrieval feeds source registry.
- [CONTENT_EXTRACTION.md](CONTENT_EXTRACTION.md) — extraction provenance.
- [EVIDENCE_MODEL.md](EVIDENCE_MODEL.md) — evidence store.
- [SOURCE_QUALITY.md](SOURCE_QUALITY.md) — trust classification.
- [CITATION_VERIFICATION.md](CITATION_VERIFICATION.md) — citation locators.
