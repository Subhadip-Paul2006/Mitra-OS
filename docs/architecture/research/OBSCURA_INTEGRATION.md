# Obscura Integration

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Document Obscura feasibility research honestly. Per section 11 of the Phase 07 specification, the Obscura project identity is ambiguous — multiple distinct projects share the "Obscura" name. The integration is therefore marked **UNVERIFIED**. A provider-neutral browser adapter is documented as the fallback.

## Obscura project research findings

Multiple projects share the name "Obscura":

| Project | Description | Repository | Status |
|---------|-------------|------------|--------|
| h4ckf0r0day/obscura | Headless browser for AI agents | github.com/h4ckf0r0day/obscura | UNVERIFIED |
| typerobot/obscura | Headless browser engine in Rust | github.com/typerobot/obscura | UNVERIFIED |
| obscura.sh | "Give every agent its own browser" | obscura.sh | UNVERIFIED |
| highlightsx.github.io/obscura | Headless browser in Rust without Chromium | highlightsx.github.io/obscura | UNVERIFIED |

**Finding**: The project identity is ambiguous. No single authoritative Obscura project could be confirmed from the search results. License, maintainer, current release, supported platforms, supported API, browser integration mechanism, authentication requirements, security boundaries, maintenance status, Rust compatibility, and operational limitations are all **UNVERIFIED**.

## Integration decision

**Do not invent an Obscura API or assume capabilities not established by documentation.**

The Obscura integration is marked **UNVERIFIED**. Instead of a dedicated Obscura adapter contract, Phase 07 documents a **provider-neutral browser adapter** (see BROWSER_INTEGRATION.md) that can be parameterized for any future browser automation backend, including Obscura if its identity and capabilities are later verified.

## Conceptual adapter lifecycle (provider-neutral)

If a browser backend (including a verified Obscura) is later integrated:

| Stage | Responsibility |
|-------|----------------|
| Adapter lifecycle | Initialize / shutdown browser backend; health checks |
| Session ownership | Research task owns session; isolated profile per task |
| Navigation | Navigate to URL; respect URL allowlists/denylists |
| Page retrieval | Retrieve page content; enforce timeouts and size limits |
| DOM extraction | Where supported, extract structured page data |
| Screenshot extraction | Where supported, capture screenshots |
| Timeouts | Configurable per navigation and extraction |
| Cancellation | Abort in-flight operations on user cancellation |
| Error handling | Classify errors; surface to user; no silent retry |
| Resource limits | Bound RAM/CPU per browser session |
| Security restrictions | SSRF protection, DNS rebinding guards, no credential extraction |

## Obscura-specific reservations (if later verified)

- License compatibility with Mitra OS (zero-cost, no paid fallback).
- Rust FFI compatibility or native Rust crate availability.
- Windows 10/11 x64 support on 4 GB RAM.
- Security boundary between browser process and Mitra Core.
- No silent access to saved credentials or cookies.
- Bounded, cancellable automation.

## Documentation-only boundary

No Obscura adapter, browser backend integration, or browser automation exists. Obscura is not installed or executed. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [RESEARCH_ARCHITECTURE.md](RESEARCH_ARCHITECTURE.md) — unified research subsystem.
- [RETRIEVAL_ROUTING.md](RETRIEVAL_ROUTING.md) — Obscura as retrieval mode 3 (UNVERIFIED).
- [BROWSER_INTEGRATION.md](BROWSER_INTEGRATION.md) — provider-neutral browser adapter.
- [BROWSER_SECURITY.md](BROWSER_SECURITY.md) — browser threat model.
