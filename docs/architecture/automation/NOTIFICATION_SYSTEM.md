# Notification System

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design Mitra Notify. Guaranteed delivery is not claimed for any external channel.

## Channels

| Channel | Notes |
|---------|-------|
| Desktop notifications | Windows toast; requires active user session |
| Tray notifications | Visible in the system tray area |
| Voice announcements | Subject to spoken-privacy policy |
| In-app notifications | Shown inside Mitra surfaces |
| Email | Authorized connector only |
| Telegram | Authorized connector only |
| Slack | Authorized connector only |

## Notification contract

| Field | Meaning |
|-------|---------|
| Priority | Urgent, normal, or low |
| Quiet hours | Delivery suppressed or held until quiet hours end |
| Privacy sensitivity | Public, private, or sensitive |
| Delivery channels | Ordered channel preferences per notification kind |
| Channel availability | Each channel reports availability before dispatch |
| Deduplication | Same event produces one notification record |
| Grouping | Related low-priority notifications are coalesced |
| Delivery status | Delivered, queued, failed, or expired |
| Retry | Bounded retries for external channels |
| User acknowledgment | Optional read acknowledgment |
| Expiration | Undelivered notifications expire after a bounded window |

## Rules

- Sensitive content is never announced aloud without an appropriate privacy policy.
- Quiet hours suppress non-urgent delivery; urgent notifications still respect the user's emergency setting.
- Notification delivery failure never marks the underlying task failed; delivery is separate from completion and remains observable.

## Routing diagram

```mermaid
flowchart LR
    NM[Notification Manager] --> Privacy[Privacy sensitivity check]
    Privacy --> Quiet{Quiet hours?}
    Quiet -- Yes and not urgent --> Hold[Hold until quiet hours end]
    Quiet -- No --> Channel[Pick available channel]
    Channel --> Desktop[Desktop or tray]
    Channel --> InApp[In-app]
    Channel --> Voice[Voice announcement]
    Channel --> External[Authorized email, Telegram, or Slack]
    Hold --> NM
    Desktop --> Record[Record delivery status]
    InApp --> Record
    Voice --> Record
    External --> Record
```

Notification failure to deliver must remain observable; it must never silently change task outcome.

## Cross-references

- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval request delivery.
- [VOICE_AUTOMATION.md](VOICE_AUTOMATION.md) — spoken notification privacy.
- [MEMORY_AND_PERSONALIZATION.md](MEMORY_AND_PERSONALIZATION.md) — notification preferences.
- [OBSERVABILITY.md](OBSERVABILITY.md) — delivery metrics.