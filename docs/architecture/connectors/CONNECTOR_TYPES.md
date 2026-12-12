# Connector Types

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Compare the six connector categories supported by Mitra Connect: native, REST API, MCP, browser-based, event-driven, and file-based. MCP is not assumed to be required for every integration; the appropriate category is chosen per use case.

## Connector category comparison

| Category | Suitable use cases | Authentication | Permissions | Offline availability | Reliability | Latency | RAM/CPU impact | Security boundaries | Failure recovery | Installation | Rust feasibility |
|----------|-------------------|----------------|-------------|----------------------|-------------|---------|----------------|---------------------|------------------|--------------|------------------|
| Native | Windows apps, local files, Notepad | Windows login / DPAPI / Credential Manager | File system + process launch | Full (local) | High | Low | Low | Process/session isolation | Retry launch, file lock handling | Native installer / MSI | High |
| REST API | Google Calendar, Gmail, Drive, GitHub, Slack | OAuth 2.0 + PKCE | Scope-based | Read-through cache | Medium | Medium | Medium | Token scope + network allowlist | Backoff, idempotent retries | Manifest + OAuth | High |
| MCP | Third-party MCP servers, tool integrations | Server-defined (none/OAuth) | Tool allowlist | Limited (server-dependent) | Medium | Medium | Medium | Subprocess isolation, network restrictions | Server restart, tool timeout | MCP server binary/config | Medium |
| Browser-based | Apps without APIs, web portals | Existing browser session / SSO | Session-bound | None (requires browser) | Low | High | High | Profile isolation, navigation restrictions | Session refresh, CAPTCHA block | Browser profile + driver | Medium |
| Event-driven | Webhooks, polling, app events | Webhook secret / token | Event subscription | Queue mutations | Medium | Low/Medium | Low | Origin validation, replay protection | Dead-letter queue, backoff | Manifest + webhook endpoint | High |
| File-based | Local files, .txt/.md notes, import/export | File ACLs | Read/write file scope | Full (local) | High | Low | Low | File traversal guards, reparse point checks | File lock recovery, atomic writes | None (uses existing files) | High |

## Native connectors

**Use cases:** Windows Notepad, local text files, local calendar store, Windows APIs.

**Authentication:** Current Windows user session; optional DPAPI or Windows Credential Manager for stored secrets.

**Permissions:** File system read/write scope, process launch rights. File traversal and reparse-point guards apply.

**Offline availability:** Full — operates entirely on-device.

**Reliability:** High — local file APIs and process launch are dependable.

**Latency:** Low — no network round trips.

**RAM/CPU impact:** Low — minimal overhead beyond the target application.

**Security boundaries:** Run under the user session; do not elevate privileges. File locking and concurrent-edit handling required.

**Failure recovery:** Retry process launch, handle file locks, atomic writes with temp files.

**Installation requirements:** None beyond the target application being installed.

**Rust implementation feasibility:** High — std `std::process`, `std::fs`, `winapi`/`windows-rs` for Windows APIs.

## REST API connectors

**Use cases:** Google Calendar, Gmail, Google Drive, YouTube, GitHub, Slack, Telegram.

**Authentication:** OAuth 2.0 authorization code with PKCE; refresh tokens; scope minimization.

**Permissions:** OAuth scopes map to read/write; high-impact actions (send email, delete event, create issue) require explicit approval.

**Offline availability:** Read-through cache only; writes queue until online.

**Reliability:** Medium — dependent on network and provider availability.

**Latency:** Medium — network round trips plus provider latency.

**RAM/CPU impact:** Medium — HTTP connection pooling, JSON parsing, cache.

**Security boundaries:** Token scope + network allowlist; credentials never in logs or prompts; SSRF protections.

**Failure recovery:** Exponential backoff, idempotent retries, tombstones for deletes, sync tokens for recovery.

**Installation requirements:** Manifest registration, OAuth client configuration, network access.

**Rust implementation feasibility:** High — `reqwest`, `serde_json`, `tokio` ecosystem.

## MCP connectors

**Use cases:** Third-party MCP servers exposing tools, resources, prompts.

**Authentication:** Server-defined; may be none, OAuth, or bearer token. Advertised permissions are not sufficient authorization — Mitra's permission gateway still applies.

**Permissions:** Tool allowlist; each tool invocation checked against the permission gateway.

**Offline availability:** Limited — depends on the MCP server and transport (stdio vs HTTP).

**Reliability:** Medium — subprocess or network dependency.

**Latency:** Medium — MCP round trip plus server processing.

**RAM/CPU impact:** Medium — MCP subprocess overhead per server.

**Security boundaries:** Treat third-party MCP servers as potentially untrusted; subprocess isolation, network restrictions, resource controls, tool result validation, audit logging.

**Failure recovery:** Server restart, tool invocation timeout, cancellation, dead-letter for failed tool calls.

**Installation requirements:** MCP server binary or config, transport (stdio/HTTP/SSE), server trust classification.

**Rust implementation feasibility:** Medium — Rust MCP client libraries exist but ecosystem is maturing; evaluate license and maintenance.

**MCP is not required for every integration.** Prefer native or REST API connectors where a direct, auditable integration exists; use MCP for third-party tool ecosystems where no native integration is available.

## Browser-based connectors

**Use cases:** Web applications without suitable APIs, portals requiring login.

**Authentication:** Existing Chrome/Edge session or SSO; no credential extraction from browser profiles.

**Permissions:** Session-bound; navigation restrictions; explicit approval before external actions.

**Offline availability:** None — requires an active browser session.

**Reliability:** Low — DOM structure changes, CAPTCHA, MFA break automation.

**Latency:** High — page load and DOM interaction.

**RAM/CPU impact:** High — browser instance overhead.

**Security boundaries:** Browser profile isolation, prompt injection and malicious page handling, download safety, SSRF protections, session expiration.

**Failure recovery:** Session refresh, CAPTCHA/MFA block surfaced to user, navigation retry limits.

**Installation requirements:** Browser profile, automation framework (evaluated, not adopted), Obscura integration where appropriate.

**Rust implementation feasibility:** Medium — browser automation in Rust is limited; evaluate carefully.

**Detailed research/browser architecture remains Phase 07.**

## Event-driven connectors

**Use cases:** Webhooks, polling, application events (GitHub issue assignment, Slack message match).

**Authentication:** Webhook secret, bearer token, or provider signature validation.

**Permissions:** Event subscription scope; deduplication by event identity.

**Offline availability:** Mutations queued while offline; delivered on restore.

**Reliability:** Medium — depends on webhook delivery and polling.

**Latency:** Low/Medium — webhook near real-time; polling interval dependent.

**RAM/CPU impact:** Low — bounded queues, retry logic.

**Security boundaries:** Origin validation, replay attack protection, HMAC signature verification.

**Failure recovery:** Dead-letter queue, exponential backoff, delivery guarantees (at-least-once with deduplication).

**Installation requirements:** Manifest registration, webhook endpoint or poll configuration.

**Rust implementation feasibility:** High — HTTP server + bounded queue + retry.

## File-based connectors

**Use cases:** Local .txt/.md notes, calendar .ics import/export, document import/export.

**Authentication:** Windows file ACLs; current user session.

**Permissions:** Read/write file scope; directory allowlist; no traversal outside allowed roots.

**Offline availability:** Full — local file operations.

**Reliability:** High — local file system.

**Latency:** Low — disk I/O only.

**RAM/CPU impact:** Low — file reads/writes, encoding handling.

**Security boundaries:** File traversal guards, reparse point checks, file locking, encoding validation (UTF-8), concurrent edit handling.

**Failure recovery:** File lock recovery, atomic writes, corruption detection.

**Installation requirements:** None — uses existing files.

**Rust implementation feasibility:** High — `std::fs`, `walkdir`, `notify` for file change monitoring.

## Documentation-only boundary

No connector implementations exist. These comparisons are architectural guidance only; all feasibility ratings are UNVERIFIED and UNBENCHMARKED.
