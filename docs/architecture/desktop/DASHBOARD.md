# Dashboard — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code or dashboard implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed main dashboard for the Mitra OS desktop application: assistant status, recent conversations, active tasks, scheduled automations, resource usage summary, important notifications, connected services, model availability, privacy status, and quick actions. Avoids excessive background polling.

## Dashboard layout

Proposed home page panels:

| Panel | Content | Update trigger |
|-------|---------|----------------|
| Assistant status | Online / offline / listening / thinking / idle | Event-driven from core |
| Recent conversations | Last 5 conversations, resume action | On open / new conversation |
| Active tasks | Running tasks with progress and cancel action | Event-driven from scheduler |
| Scheduled automations | Next 5 scheduled automations | On open / schedule change |
| Resource usage summary | CPU/RAM indicator (4 GB-aware) | Periodic, bounded polling |
| Important notifications | Unread high-priority notifications | On new notification |
| Connected services | Connected accounts with revocation action | On connection change |
| Model availability | Local/cloud model status | On model change |
| Privacy status | Active permissions summary | On permission change |
| Quick actions | New chat, voice, task, automation | Static |

## State definitions

- **Loading**: skeleton panels with "Loading…" per panel; no panel blocks another.
- **Error**: individual panel error with retry action; other panels remain usable.
- **Offline**: cached content shown where available; network-dependent panels show "Offline" with retry when online.
- **Unavailable**: panel hidden or shown as unavailable with reason (e.g., health feature disabled).

## Background polling

- No excessive background polling.
- Resource usage summary uses bounded, infrequent polling.
- Assistant status and task state are event-driven from Mitra Core via IPC.
- Notifications pushed from core rather than polled.

## Quick actions

Static quick actions on Home:
- New conversation
- Start voice interaction
- Create task
- Open automation dashboard
- Open settings
- Open privacy center

Quick actions do not execute sensitive operations without confirmation.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Conversation Interface](CONVERSATION_INTERFACE.md)
- [Automation Dashboard](AUTOMATION_DASHBOARD.md)
- [Notification Center](NOTIFICATION_CENTER.md)
- [Model Management](MODEL_MANAGEMENT.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
