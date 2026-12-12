# OAuth and Credential Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design OAuth 2.0 / 2.1 authorization and secure credential storage for Mitra Connect: authorization code with PKCE, local callback handling, state validation, redirect URI handling, token acquisition, refresh token rotation, scope minimization, token expiry, revocation, account switching, multi-account isolation, consent renewal, and authentication failures. No actual OAuth execution, access tokens, or account access occurs during this documentation phase.

## OAuth authorization code with PKCE flow

```mermaid
sequenceDiagram
    participant User as User
    participant UX as Management UX
    participant OA as OAuth Manager
    participant AS as Authorization Server
    participant CB as Credential Broker

    User->>UX: connect account
    UX->>OA: start authorization (scopes, code_verifier)
    OA->>AS: authorization request (code_challenge, state, redirect_uri)
    AS->>User: consent prompt
    User->>AS: approve / deny
    AS->>OA: authorization code + state (via local callback)
    OA->>OA: validate state matches
    OA->>AS: token request (code, code_verifier, redirect_uri)
    AS-->>OA: access token + refresh token
    OA->>CB: store tokens (secure storage)
    CB-->>OA: stored
    OA-->>UX: account connected
```

## Token refresh sequence

```mermaid
sequenceDiagram
    participant CM as Connector Manager
    participant OA as OAuth Manager
    participant AS as Authorization Server
    participant CB as Credential Broker

    CM->>OA: access token expired
    OA->>CB: retrieve refresh token
    CB-->>OA: refresh token
    OA->>AS: refresh token grant
    AS-->>OA: new access token [+ new refresh token]
    OA->>CB: store new tokens
    CB-->>OA: stored
    OA-->>CM: access token refreshed
```

## Token revocation sequence

```mermaid
sequenceDiagram
    participant User as User
    participant UX as Management UX
    participant CM as Connector Manager
    participant OA as OAuth Manager
    participant AS as Authorization Server
    participant CB as Credential Broker

    User->>UX: revoke account access
    UX->>CM: revoke connector X
    CM->>OA: revoke tokens
    OA->>CB: retrieve access/refresh tokens
    CB-->>OA: tokens
    OA->>AS: revocation request
    AS-->>OA: revocation acknowledged
    OA->>CB: delete stored tokens
    CB-->>OA: deleted
    CM->>CM: clear local cache + stop sync
    CM-->>UX: account revoked
```

## Account isolation sequence

```mermaid
sequenceDiagram
    participant UX as Management UX
    participant CM as Connector Manager
    participant CB as Credential Broker

    UX->>CM: switch to account B
    CM->>CB: load account B tokens
    CB-->>CM: account B isolated tokens
    CM->>CM: account A tokens not accessible to B
    CM-->>UX: account B active
```

## OAuth design elements

| Element | Design |
|---------|--------|
| Authorization grant | Authorization Code with PKCE (public client, no client secret) |
| Local callback | Loopback redirect URI on localhost; short-lived listener |
| State validation | Cryptographically random state; validated on callback |
| Redirect URI | Pre-registered per provider; exact match required |
| Token acquisition | Token endpoint with code + code_verifier |
| Refresh token rotation | Rotate on refresh where provider supports; detect reuse |
| Scope minimization | Request only scopes needed for connector capabilities |
| Token expiry | Track expires_at; refresh proactively before use |
| Token revocation | Call provider revocation endpoint; delete local tokens |
| Account switching | Isolated token storage per account; no cross-account leakage |
| Multi-account isolation | Separate credential entries keyed by account + connector |
| Consent renewal | Re-prompt on scope expansion or provider-required re-consent |
| Authentication failures | Surface to user; distinguish transient vs fatal; bounded retries |

## Secure storage evaluation

| Option | Description | Consideration |
|--------|-------------|---------------|
| Windows Credential Manager | Native Windows credential vault | Preferred for Windows; integrates with user session |
| DPAPI | Data Protection API encryption | Suitable for at-rest encryption tied to user/machine |
| File-based (encrypted) | Encrypted local file fallback | Last resort; key management required |

Credentials never appear in ordinary logs or AI prompts. Token material is delivered to adapters on demand and not retained in memory longer than necessary.

## Connector scope documentation (examples, not invented provider scopes)

| Connector | Read scope example | Write scope example | Notes |
|-----------|-------------------|---------------------|-------|
| Google Calendar | calendar.read | calendar.write | Scopes per Google Calendar API docs; not invented |
| Google Drive | drive.read | drive.write | Scopes per Google Drive API docs; not invented |
| Gmail | gmail.read | gmail.send | Scopes per Gmail API docs; not invented |
| GitHub | repo.read | repo.write | Scopes per GitHub API docs; not invented |
| Slack | channels.read | chat.write | Scopes per Slack API docs; not invented |
| Telegram | bot.read | bot.send | Scopes per Telegram Bot API docs; not invented |

Scope names above are illustrative placeholders; actual provider scope strings must be verified against current provider documentation before implementation.

## Documentation-only boundary

No OAuth flow, token storage, refresh, revocation, or credential broker exists. No actual OAuth execution, no access tokens, no account access, no real credentials. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) — MCP client and trust boundaries.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — OAuth token theft threat and controls.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — OAuth library and provider documentation evaluation.
