# Research Workspace — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, research integration, or browser implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed research workspace integrated with Phase 07 research architecture: research sessions, source lists, citation viewer, search progress, evidence summaries, download permissions, source verification, export. Preserves UNVERIFIED labels for unsupported claims. Does not assume Obscura integration is confirmed.

## Core behaviors

- **Research sessions**: user creates a session; sources and findings collected per session.
- **Source lists**: list of sources gathered during research; each with URL, title, access date.
- **Citation viewer**: view citations inline; citation source shown; citations never fabricated.
- **Search progress**: search in-progress indicator; results accumulate as found.
- **Evidence summaries**: summary of evidence supporting a claim; confidence labeled.
- **Download permissions**: downloading a source requires explicit permission; downloaded files scanned for safety.
- **Source verification**: each source marked verified / unverified / failed.
- **Export**: research session exportable; export includes source list and confidence labels.

## UNVERIFIED labels

- Unsupported claims are labeled UNVERIFIED; never presented as fact.
- Source verification status shown per source: verified, unverified, or failed.
- No claim of confirmed integration with any external research service.

## Error states

- Search failure: "Search failed" with retry action.
- Source unavailable: "Source unavailable" with skip/remove action.
- Download denied: "Download requires permission" with permission-center action.
- Citation missing: "No citation available" — claim not presented as verified.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Phase 07 Research Architecture](../../research/INDEX.md) — baseline (reference only)
- [Health Information Retrieval](../../health/HEALTH_INFORMATION_RETRIEVAL.md) — provenance rules (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
