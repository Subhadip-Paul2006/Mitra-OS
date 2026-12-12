# GitHub, Slack and Telegram Connectors

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design GitHub (repository discovery, issues, pull requests, code review context, authorized repository changes), Slack (channel search, messages, workflow notifications, authorized posting), and Telegram (bot messaging, notifications, user-approved task delivery) connectors. Document authentication, token storage, rate limits, scope boundaries, webhooks or polling, offline limitations, approval requirements, message deduplication, and retry policies. Does not assume all integrations have free unlimited API usage.

## GitHub connector

**Capabilities:** Repository discovery, issues, pull requests, code review context, authorized repository changes.

**Authentication:** OAuth 2.0; personal access tokens where appropriate.

**Rate limits:** GitHub API rate limits (UNVERIFIED); authenticated higher than unauthenticated.

**Webhooks or polling:** Webhooks for real-time; polling fallback.

**Offline limitations:** Read-only cache; writes queue until online.

**Approval requirements:** Repository changes (create issue, PR, comment) require explicit approval.

**Message deduplication:** Deduplicate by GitHub event ID.

**Retry policies:** Exponential backoff on 403/429/5xx.

## Slack connector

**Capabilities:** Channel search, messages, workflow notifications, authorized posting.

**Authentication:** OAuth 2.0; bot token / user token.

**Rate limits:** Slack API rate limits (UNVERIFIED).

**Webhooks or polling:** Events API (webhook) preferred; polling fallback.

**Offline limitations:** Notifications queued; posting requires online.

**Approval requirements:** Posting to channels requires explicit approval.

**Message deduplication:** Deduplicate by Slack message/ts.

**Retry policies:** Exponential backoff on rate-limited responses.

## Telegram connector

**Capabilities:** Bot messaging, notifications, user-approved task delivery.

**Authentication:** Bot token (Telegram Bot API).

**Rate limits:** Telegram Bot API rate limits (UNVERIFIED).

**Webhooks or polling:** getUpdates polling or webhook.

**Offline limitations:** Messages queued; sending requires online.

**Approval requirements:** Sending messages requires explicit approval.

**Message deduplication:** Deduplicate by update_id.

**Retry policies:** Exponential backoff on 429/5xx.

## Comparison table

| Connector | Auth | Rate limit | Webhook/poll | Offline | Write approval | Rust feasibility |
|-----------|------|------------|--------------|---------|----------------|------------------|
| GitHub | OAuth / PAT | API limits (UNVERIFIED) | Webhook + poll | Read cache | Yes | High |
| Slack | OAuth | API limits (UNVERIFIED) | Events API + poll | Queued | Yes | High |
| Telegram | Bot token | API limits (UNVERIFIED) | Webhook + poll | Queued | Yes | High |

All rate limit and API claims are UNVERIFIED against current provider documentation.

## GitHub notification processing sequence

```mermaid
sequenceDiagram
    participant GH[GitHub]
    participant GC[GitHub Connector]
    participant SE[Sync Engine]
    participant Tasks[Mitra Tasks]

    GH->>GC: webhook: issue assigned
    GC->>SE: queue notification event
    SE->>Tasks: create reminder (user-approved rule)
    Tasks-->>GC: reminder created
    GC-->>GH: webhook acknowledged (200)
```

## Slack message matching sequence

```mermaid
sequenceDiagram
    participant Slack[Slack]
    participant SC[Slack Connector]
    participant PGW[Permission Gateway]
    participant Tasks[Mitra Tasks]

    Slack->>SC: event: message in channel
    SC->>PGW: check read permission + matching rule
    PGW-->>SC: rule matches + approved
    SC->>Tasks: create task from message
    Tasks-->>SC: task created
    SC-->>Slack: acknowledgment
```

## Telegram task delivery sequence

```mermaid
sequenceDiagram
    participant Tasks[Mitra Tasks]
    participant TC[Telegram Connector]
    participant TG[Telegram Bot API]
    participant User[User]

    Tasks->>TC: deliver notification (user-approved)
    TC->>TG: sendMessage (chat_id, text)
    TG-->>TC: message sent
    TC-->>Tasks: delivery confirmed
    Tasks-->>User: notification delivered
```

## Documentation-only boundary

No GitHub/Slack/Telegram API client, webhook server, bot token storage, or message delivery implementation exists. No live API calls, no account access, no messages sent. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — universal connector framework.
- [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) — REST API and event-driven categories.
- [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) — token storage.
- [CONNECTOR_EVENTS.md](CONNECTOR_EVENTS.md) — connector-to-Tasks integration.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — polling and webhook resource profiles.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — provider API evaluation.
