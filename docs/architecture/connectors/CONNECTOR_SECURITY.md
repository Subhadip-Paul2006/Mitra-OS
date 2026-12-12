# Connector Security

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Extend the Mitra security model to cover connector-specific threats: OAuth token theft, malicious MCP servers, prompt injection through connector data, unauthorized external writes, cross-account data leakage, scope escalation, connector supply-chain compromise, SSRF, local file traversal, Windows reparse points, browser session compromise, webhook spoofing, replay attacks, rate-limit abuse, sensitive cache exposure, and connector revocation failures. Defines deterministic security controls and a threat-to-control matrix.

## Trust boundaries

```mermaid
flowchart TB
    subgraph External [External systems / untrusted]
        Provider[Provider APIs]
        MCPServer[Third-party MCP server]
        WebPage["Web page (browser)"]
        Webhook[Webhook source]
    end

    subgraph Mitra [Mitra Trust Boundary]
        PGW[Permission Gateway]
        CB[Credential Broker]
        Cache[Offline cache]
        Events[Event adapter]
    end

    Provider -->|tokens + data| CB
    Provider -->|"data (untrusted)"| Cache
    MCPServer -->|"tool results (untrusted)"| PGW
    WebPage -->|"DOM (untrusted)"| PGW
    Webhook -->|"events (untrusted)"| PGW
    PGW -->|allow / deny| CB
    PGW -->|allow / deny| Cache
    style External fill:#f96,stroke:#333
    style Mitra fill:#9f6,stroke:#333
```

## Threat-to-control matrix

| Threat | Control |
|--------|---------|
| OAuth token theft | Secure storage (Credential Manager / DPAPI); tokens delivered on demand; short access token lifetime; refresh token rotation |
| Malicious MCP servers | Trust classification; subprocess isolation; network restrictions; tool allowlist; result validation; audit logging |
| Prompt injection through connector data | Treat all connector data as untrusted; sanitize before AI prompts; no automatic action on external text |
| Unauthorized external writes | Write operations require explicit approval; write ≠ read permissions |
| Cross-account data leakage | Per-account credential isolation; no cross-account token access |
| Scope escalation | Scope minimization; re-consent on scope expansion; gateway enforces granted scopes only |
| Connector supply-chain compromise | Manifest integrity verification; trust classification; signed manifests (future) |
| SSRF | Network allowlist; block local/private IP ranges; validate outbound URLs |
| Local file traversal | Directory allowlist; reparse point guards; path canonicalization |
| Windows reparse points | Reparse point detection; block symlink/junction traversal outside allowed roots |
| Browser session compromise | Isolated browser profile; no credential extraction; user approval before actions |
| Webhook spoofing | HMAC signature validation; origin validation; replay protection |
| Replay attacks | Operation IDs; idempotency; nonce/state validation in OAuth |
| Rate-limit abuse | Per-connector rate limit manager; backoff; quota tracking |
| Sensitive cache exposure | Cache encryption consideration; retention limits; restricted memory for sensitive data |
| Connector revocation failures | Revocation clears tokens + cache; revocation state enforced even if provider revocation call fails |

## Deterministic security controls

1. **Authorization gateway**: every external action (read or write) checked before execution.
2. **Read/write separation**: read permission does not imply write permission.
3. **Explicit approval for high-impact actions**: send email, delete event, create issue, post message.
4. **Credential isolation**: per-connector, per-account; never in logs or AI prompts.
5. **Revocation enforcement**: revoked connector cannot act via cached credentials.
6. **Input validation**: all external content validated, sanitized, size-bounded.
7. **Network restrictions**: allowlist; SSRF protections; no unexpected outbound connections.
8. **File system guards**: directory allowlist; traversal and reparse point protection.
9. **Audit logging**: lifecycle, auth, sync, errors; credentials excluded.
10. **Failure isolation**: connector failures cannot crash Mitra Core; timeouts, cancellation, bounded retries.

## MCP trust boundary details

Third-party MCP servers are potentially untrusted:
- Server capabilities are not trusted authorization.
- Tool results validated against schema and size limits.
- Subprocess isolation for stdio servers.
- Network restrictions for HTTP/SSE servers.
- Audit logging of all tool invocations.

## OAuth security

- PKCE mandatory for public clients.
- State parameter validated on callback.
- Redirect URI exact match.
- Refresh token rotation where supported.
- Revocation calls provider endpoint; local tokens deleted regardless of provider response.

## Documentation-only boundary

No permission gateway, credential broker, trust classifier, manifest verifier, or audit logger exists. No security controls are implemented. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — permission gateway, credential broker.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP trust boundaries and server isolation.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — OAuth security and secure storage.
- [CONNECTOR_PRIVACY.md](CONNECTOR_PRIVACY.md) — privacy and data retention.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — security library evaluation.
