# Google Maps Connector

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design the Google Maps connector: place search, opening map locations, opening navigation, directions, route planning, location sharing with consent, saved location references, travel-time retrieval where authorized. Separates opening Google Maps URLs from programmatic Maps API access, offline map capabilities, and alternative map providers. Does not assume programmatic Google Maps APIs are free or available without billing.

## Maps capability matrix

| Capability | Mechanism | Offline? | Billing? | Consent? | Status |
|------------|-----------|----------|----------|----------|--------|
| Open Google Maps URL | URL scheme / browser | No | No | Location reveal | UNVERIFIED |
| Place search | Google Maps API (Places) | No | Yes | Query | UNVERIFIED |
| Directions / route planning | Google Maps API (Directions) | No | Yes | Origin/destination | UNVERIFIED |
| Travel time retrieval | Google Maps API | No | Yes | Route | UNVERIFIED |
| Location sharing consent | User-initiated | No | Yes | Explicit | UNVERIFIED |
| Saved location references | Local store | Yes | No | None | UNVERIFIED |
| Offline maps | OpenStreetMap regional packages | Yes | No | None | UNVERIFIED |
| Alternative providers | OpenStreetMap / others | Yes | No | None | UNVERIFIED |

All Google Maps API claims (billing, quotas, availability) are UNVERIFIED against current documentation.

## Four approaches, separated

1. **Opening Google Maps URLs** — launch browser or maps app with a `https://maps.google.com/?q=...` URL. No API key, no billing, reveals location to browser/maps provider.
2. **Programmatic Maps API access** — Google Maps Platform APIs (Places, Directions, Distance Matrix). Requires API key/billing account, subject to quotas and pricing.
3. **Offline map capabilities** — OpenStreetMap-based regional map packages stored locally; no network, no billing.
4. **Alternative map providers** — OpenStreetMap, other tile providers; evaluate licensing, attribution, data size.

## Route request sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Maps UI
    participant MC as Maps Connector
    participant GMA[Google Maps API]
    participant OSM[OpenStreetMap offline]

    User->>UI: request directions (origin -> destination)
    UI->>MC: route request
    alt online + API configured
        MC->>GMA: directions request (origin, destination, mode)
        GMA-->>MC: route + travel time
        MC-->>UI: route displayed
    else offline or no API
        MC->>OSM: offline route lookup
        OSM-->>MC: approximate route
        MC-->>UI: route displayed (offline, approximate)
    end
```

## Location permission flow

```mermaid
sequenceDiagram
    participant User as User
    participant UI as Maps UI
    participant MC as Maps Connector
    participant PGW as Permission Gateway

    User->>UI: share my location
    UI->>MC: location request
    MC->>PGW: request location permission
    PGW->>User: consent prompt (location sharing)
    User->>PGW: approve / deny
    PGW-->>MC: decision
    alt approved
        MC->>MC: acquire location (system API)
        MC-->>UI: location + map context
    else denied
        MC-->>UI: location denied
    end
```

## Offline map fallback architecture

```mermaid
flowchart TB
    User[User requests map]
    Net{Network available?}
    API{Maps API configured?}
    Online[Online: Google Maps API / URL]
    Offline[Offline: OpenStreetMap regional package]
    Approx[Approximate route, marked offline]

    User --> Net
    Net -->|yes| API
    Net -->|no| Offline
    API -->|yes| Online
    API -->|no| Approx
    Offline --> Approx
```

## Licensing, attribution, data size, operational constraints

- Google Maps Platform: requires billing account, API keys, quotas, attribution per Google terms. Pricing UNVERIFIED.
- OpenStreetMap: ODbL license, attribution required, regional package data size varies.
- Offline maps: storage cost on 4 GB devices; regional package selection needed.

## Documentation-only boundary

No Maps API client, URL launcher, offline map store, or routing implementation exists. No live API calls, no location access, no billing account. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — REST API and native categories.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — API key / credential storage.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — Google Maps and OpenStreetMap evaluation.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — offline map storage on 4 GB profile.
