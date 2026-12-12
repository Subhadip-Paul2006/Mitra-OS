# Technology Feasibility

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Research official documentation for connector-relevant technologies and produce a comparison matrix. Clearly separates verified capabilities from assumptions. Does not invent free quotas or provider pricing. All provider claims UNVERIFIED against current documentation; research date 2026-12-10.

## Technology comparison matrix

| Technology | Official source | Capabilities | Authentication | Licensing | Quotas | Offline | Windows | Rust integration | Resource impact | Risks | Verification |
|------------|-----------------|--------------|----------------|-----------|--------|---------|---------|------------------|-----------------|-------|--------------|
| Model Context Protocol | modelcontextprotocol.io | Tools, resources, prompts, sampling | Server-defined | MIT (spec) | None (spec) | Transport-dependent | Yes | Client libs emerging | Medium per server | Untrusted servers | UNVERIFIED |
| OAuth 2.0 / 2.1 | oauth.net, RFC 6749 | Authorization grants | Auth code + PKCE | Open standard | None | N/A | Yes | crates available | Low | Token theft | UNVERIFIED |
| Google Calendar API | developers.google.com/calendar | CRUD events, sync tokens | OAuth 2.0 | Google ToS | Quota units (UNVERIFIED) | No | Yes | REST via reqwest | Medium | Billing required | UNVERIFIED |
| Google Maps URLs | developers.google.com/maps | URL launch, navigation | None | Google ToS | None | No | Yes | URL launch | Low | Location reveal | UNVERIFIED |
| Google Maps Platform | developers.google.com/maps | Places, Directions, Distance Matrix | API key / OAuth | Google ToS | Quota + billing | No | Yes | REST via reqwest | Medium | Billing required | UNVERIFIED |
| YouTube Data API | developers.google.com/youtube | Search, metadata, captions | OAuth 2.0 / API key | Google ToS | Quota units (UNVERIFIED) | No | Yes | REST via reqwest | Medium | Quota limits | UNVERIFIED |
| Gmail API | developers.google.com/gmail | Read, send, draft, labels | OAuth 2.0 | Google ToS | Quota units (UNVERIFIED) | Read cache | Yes | REST via reqwest | Medium | Billing required | UNVERIFIED |
| Google Drive API | developers.google.com/drive | Files, upload, export, sharing | OAuth 2.0 | Google ToS | Quota units (UNVERIFIED) | Read cache | Yes | REST via reqwest | Medium | Billing required | UNVERIFIED |
| GitHub API | docs.github.com | Repos, issues, PRs | OAuth / PAT | GitHub ToS | Rate limits (UNVERIFIED) | Read cache | Yes | REST via reqwest | Medium | Rate limits | UNVERIFIED |
| Slack API | api.slack.com | Channels, messages, events | OAuth | Slack ToS | Rate limits (UNVERIFIED) | No | Yes | REST via reqwest | Medium | Rate limits | UNVERIFIED |
| Telegram Bot API | core.telegram.org/bots | Messaging, notifications | Bot token | Telegram ToS | Rate limits (UNVERIFIED) | No | Yes | REST via reqwest | Low | Bot limits | UNVERIFIED |
| Windows UI Automation | learn.microsoft.com | UI automation | User session | Microsoft | None | Yes | Yes | windows-rs / winapi | Medium | UI fragility | UNVERIFIED |
| Windows Credential Manager | learn.microsoft.com | Credential vault | User session | Microsoft | None | Yes | Yes | windows-rs | Low | API surface | UNVERIFIED |
| DPAPI | learn.microsoft.com | Data encryption | User/machine | Microsoft | None | Yes | Yes | windows-rs | Low | Key mgmt | UNVERIFIED |
| SQLite | sqlite.org | Embedded database | None | Public domain | None | Yes | Yes | rusqlite | Low | Concurrency | UNVERIFIED |
| Obscura | TBD | Browser automation | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD | UNVERIFIED |
| Rust MCP libraries | crates.io / github | MCP client | Transport-dependent | Varies | None | N/A | Yes | Native | Medium | Immature ecosystem | UNVERIFIED |

## Research notes per technology

### Model Context Protocol
Official specification at modelcontextprotocol.io. Defines stdio, HTTP (Streamable HTTP), and SSE transports; initialize/initialize, list tools/resources/prompts, tools/call. Third-party servers treated as potentially untrusted. Rust client libraries exist but ecosystem is immature. All claims UNVERIFIED against the current specification.

### OAuth 2.0 / 2.1
RFC 6749 (OAuth 2.0) and OAuth 2.1 best practices (PKCE mandatory for public clients, no implicit grant). Authorization code + PKCE is the selected flow. Rust crates available (oauth2, etc.). All claims UNVERIFIED.

### Google APIs (Calendar, Maps, YouTube, Gmail, Drive)
All require Google Cloud project, API keys or OAuth, and may require billing. Quota units and pricing are UNVERIFIED. Offline support is limited to read-through cache; writes require connectivity. All claims UNVERIFIED against current documentation.

### GitHub / Slack / Telegram
REST APIs with rate limits (UNVERIFIED). OAuth or token auth. Webhooks available for GitHub and Slack; polling or webhook for Telegram. All claims UNVERIFIED.

### Windows technologies
UI Automation, Credential Manager, DPAPI are Windows-native. Accessible via windows-rs / winapi crates. No cross-platform portability. All claims UNVERIFIED.

### SQLite
Embedded, public domain, excellent Rust support (rusqlite). Suitable for local scheduler persistence. Not the authoritative store for Notepad files. All claims UNVERIFIED.

### Obscura
Browser automation candidate for Phase 07. Not evaluated in depth here. All claims UNVERIFIED.

### Rust MCP libraries
Ecosystem maturing; evaluate license, security, maintenance, native build before any adoption. No crate adopted in this documentation phase.

## Feasibility summary

High feasibility (Rust-native, well-documented): OAuth 2.0/PKCE, REST API connectors (reqwest), SQLite, Windows APIs, native connectors, file-based connectors.

Medium feasibility (emerging or external dependency): MCP client libraries, browser automation, Obscura.

Low feasibility / high risk: Programmatic Google Maps API (billing required), arbitrary YouTube transcript downloading (not officially supported), CAPTCHA/MFA bypass (not permitted).

## Documentation-only boundary

No technology evaluation code, crate adoption, API key, or live integration exists. All feasibility ratings are UNVERIFIED and UNBENCHMARKED. No dependency is adopted.

## Cross-references

- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — connector category feasibility.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP client design.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth design.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — security controls.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource impact profiles.
