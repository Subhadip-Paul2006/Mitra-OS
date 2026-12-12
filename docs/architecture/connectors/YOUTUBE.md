# YouTube Connector

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the YouTube connector: video discovery, tutorial recommendations, metadata retrieval, channel lookup, playlist lookup, opening videos, authorized transcript retrieval, video reference storage, and research source citation. Documents API quota units, search costs, authentication, free-tier restrictions, transcript availability, copyright/platform restrictions, and cache policies. Does not assume arbitrary transcript downloading is officially supported. No unauthorized video downloading or DRM circumvention.

## YouTube capabilities

- Video discovery (search)
- Tutorial recommendations
- Metadata retrieval (title, description, duration, channel)
- Channel lookup
- Playlist lookup
- Opening videos (URL launch)
- Authorized transcript retrieval (where supported)
- Video reference storage (citations)
- Research source citation

## YouTube Data API research notes (to be verified)

| Item | Detail | Status |
|------|--------|--------|
| OAuth scopes | `https://www.googleapis.com/auth/youtube.readonly`, etc. | UNVERIFIED |
| Authentication | OAuth 2.0 + API key | UNVERIFIED |
| Quota units | search: 100 units, video: 1 unit, etc. | UNVERIFIED |
| Daily quota | 10,000 units default | UNVERIFIED |
| Transcript retrieval | captions API; not all videos have captions | UNVERIFIED |
| Free-tier restrictions | quota limits, no bulk downloading | UNVERIFIED |
| Video downloading | Not supported by API; no DRM circumvention | UNVERIFIED |

All provider claims above are UNVERIFIED against current YouTube Data API documentation.

## Video discovery and recommendation sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Research UI
    participant YT as YouTube Connector
    participant YDA[YouTube Data API]

    User->>UI: search tutorial (topic)
    UI->>YT: video search request
    YT->>YDA: search.list (q, type=video, maxResults)
    YDA-->>YT: video results + metadata
    YT->>YT: filter by relevance / duration / channel
    YT-->>UI: video recommendations
    UI-->>User: tutorial list
```

## Video reference and citation workflow

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Research UI
    participant YT as YouTube Connector
    participant Store[Video Reference Store]

    User->>UI: save video as research source
    UI->>YT: store video reference (ID, title, URL, metadata)
    YT->>Store: write reference with source provenance
    Store-->>YT: stored
    YT-->>UI: reference saved
    UI-->>User: video cited in research
```

## Transcript retrieval (authorized, where supported)

- Transcript retrieval only via YouTube captions API where captions exist and are authorized.
- Not all videos have captions; auto-generated captions may be inaccurate.
- No bulk transcript downloading; no unauthorized video downloading; no DRM circumvention.
- Transcripts treated as external content: untrusted, cached with freshness policy.

## Quota and free-tier restrictions

- YouTube Data API quota units per operation (UNVERIFIED).
- Daily quota limit (UNVERIFIED).
- Search operations cost more units than metadata retrieval.
- Free-tier restrictions apply; no unauthorized paid calls.

## Cache policies

- Video metadata cached with TTL; refreshed on access if stale.
- Transcripts cached only with user authorization; retention limited.
- Search results not cached indefinitely; re-query for fresh results.

## Copyright and platform restrictions

- Respect YouTube Terms of Service and API Terms of Service.
- No circumvention of DRM or platform restrictions.
- Attribution for cited videos per platform requirements.

## Documentation-only boundary

No YouTube API client, transcript downloader, video reference store, or URL launcher exists. No live API calls, no account access, no video downloading. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — REST API category.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — API key / OAuth storage.
- [CONNECTOR_PRIVACY.md](CONNECTOR_PRIVACY.md) — source provenance and retention.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — YouTube Data API evaluation.
