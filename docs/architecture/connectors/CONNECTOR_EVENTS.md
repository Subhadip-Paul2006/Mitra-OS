# Connector Events and Automation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Design integration with Mitra Tasks: connector events trigger local reminders/tasks. Examples: new calendar event → local reminder; meeting change → offline cache update; GitHub issue assignment → notification; Slack message matching user-approved rule → task; note with explicit deadline → reminder; research workflow saves authorized sources to Drive. Defines event source, trigger conditions, permission checks, deduplication, event identity, delivery guarantees, retry policies, quiet hours, notification priority, cancellation, and audit records. Avoids unrestricted autonomous cross-application actions. Detailed proactive automation architecture remains Phase 08.

## Connector event contract

| Field | Description |
|-------|-------------|
| event_id | Globally unique event identity (connector + source ID) |
| source | Connector that emitted the event |
| type | Event type (calendar.event.created, github.issue.assigned, etc.) |
| payload | Event data (sanitized, size-bounded) |
| timestamp | Event occurrence time |
| trigger_conditions | Conditions under which the event fires |
| permission_checks | Permissions required to act on the event |
| deduplication_key | Key for deduplication (event_id) |
| delivery_guarantee | At-least-once with deduplication |
| retry_policy | Exponential backoff |
| quiet_hours | Whether event respects quiet hours |
| notification_priority | Low / normal / high / urgent |
| cancellation | Whether the event can be cancelled |
| audit_record | Whether the event is logged |

## Event integration examples

| Trigger | Source | Action | Approval |
|---------|--------|--------|----------|
| New calendar event | Google Calendar | Local reminder | Yes (create reminder) |
| Meeting change | Google Calendar | Update offline cache | No (cache refresh) |
| GitHub issue assigned | GitHub | Notification | Yes (notify user) |
| Slack message matches rule | Slack | Create task | Yes (user-approved rule) |
| Note with deadline | Local notes | Propose reminder | Yes (explicit confirmation) |
| Research source saved | Research | Save to Drive | Yes (explicit approval) |

## Permission checks

- Every connector event passes through the Permission Gateway before triggering an action.
- Read events (cache updates) require read permission.
- Write events (create task, send notification) require write permission + explicit approval.
- Cross-application actions require user-approved rules.

## Deduplication

- Events deduplicated by event_id within a bounded window.
- Duplicate events dropped; audit record kept.
- Prevents duplicate reminders/tasks from redelivery.

## Delivery guarantees

- At-least-once delivery with deduplication.
- Retry on transient failure with exponential backoff.
- Dead-letter queue for repeatedly failing events.

## Retry policies

| Failure type | Retry behavior |
|--------------|----------------|
| Transient network error | Exponential backoff, bounded retries |
| Permission denied | No retry; surface to user |
| Rate limited | Backoff per provider rate limit |
| Connector offline | Queue; deliver on reconnect |

## Quiet hours

- High/urgent notifications may break quiet hours with user consent.
- Normal/low notifications deferred during quiet hours.
- Quiet hours configurable per user.

## Notification priority

| Priority | Behavior |
|----------|----------|
| Urgent | Immediate, may break quiet hours (consent) |
| High | Prompt, respects quiet hours |
| Normal | Standard delivery |
| Low | Deferred, batched |

## Cancellation

- Pending events can be cancelled before delivery.
- Cancelled events recorded in audit log.
- Cancellation propagates to retry queue and dead-letter queue.

## Audit records

- Every connector event logged: source, type, action taken, approval status, timestamp.
- Audit records exclude credentials and sensitive payload content.
- Audit records retained per connector retention policy.

## Avoid unrestricted autonomous actions

- No autonomous cross-application workflows without user-approved rules.
- Connectors propose; users approve.
- Detailed proactive automation architecture remains Phase 08.

## Documentation-only boundary

No event adapter, event queue, trigger engine, or notification delivery exists. No connector events are emitted or acted on. All behavior is conceptual guidance inside Markdown only.

## Cross-references

- [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) — event adapter component.
- [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) — event authorization boundaries.
- [CONNECTOR_MANAGEMENT_UX.md](CONNECTOR_MANAGEMENT_UX.md) — user-approved rule management.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — event queue and retry resource cost.
