# Notification Center — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, Windows notification registration, or notification implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed notification center for the Mitra OS desktop application: task completion, approval requests, scheduled reminders, errors, security alerts, model failures, connector disconnections, update availability. Integrates with Windows notifications. Protects sensitive information on locked screens. Defines notification priority and user preferences.

## Notification types

| Type | Priority | Example | Sensitive |
|------|----------|---------|-----------|
| Task completion | Normal | Task finished | No |
| Approval request | High | Task awaiting approval | Yes |
| Scheduled reminder | Normal | Reminder due | Yes |
| Error | High | Operation failed | No |
| Security alert | Critical | Permission revoked | Yes |
| Model failure | Normal | Model unavailable | No |
| Connector disconnection | Normal | Calendar disconnected | No |
| Update availability | Normal | Update ready | No |

## Notification behaviors

- **Task completion**: non-intrusive notification with view/dismiss actions.
- **Approval request**: high-priority notification requiring user response; does not auto-approve.
- **Scheduled reminders**: user-configurable reminders; may be snoozed or dismissed.
- **Errors**: error notification with retry/dismiss actions; no sensitive detail exposed.
- **Security alerts**: critical alert; cannot be suppressed; shown even when app minimized.
- **Model failures**: normal priority; suggests fallback or retry.
- **Connector disconnections**: normal priority; suggests reauthorization.
- **Update availability**: normal priority; user chooses to install or defer.

## Locked-screen protection

- Sensitive notifications (approval requests, security alerts, reminders containing personal data) are not shown in full on the Windows lock screen.
- A generic "New notification" indicator is shown on the lock screen instead.
- Full content revealed only after user unlocks and opens the notification center.

## Priority and preferences

- User may set priority per notification type.
- User may disable individual notification types.
- Critical security alerts cannot be fully disabled; may be minimized but not suppressed.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Automation Dashboard](AUTOMATION_DASHBOARD.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Update Architecture](UPDATE_ARCHITECTURE.md)
- [Model Management](MODEL_MANAGEMENT.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
