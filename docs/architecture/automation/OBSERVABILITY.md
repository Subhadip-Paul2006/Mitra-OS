# Observability

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define future metrics, audit, and privacy-preserving logs for the automation subsystem.

## Metrics

| Metric | Type | Status |
|--------|------|--------|
| Scheduled task count | Gauge | Estimated |
| Trigger count | Counter | Estimated |
| Workflow completion rate | Gauge | Estimated |
| Workflow failure rate | Gauge | Estimated |
| Missed-run count | Counter | Estimated |
| Retry count | Counter | Estimated |
| Duplicate suppression count | Counter | Estimated |
| Approval latency | Histogram | Estimated |
| Notification delivery status | Counter | Estimated |
| Cancellation latency | Histogram | Estimated |
| Background CPU usage | Gauge | Measured |
| Peak RAM | Gauge | Measured |
| Queue depth | Gauge | Estimated |
| Agent token consumption | Counter | Estimated |
| External API usage | Counter | Estimated |
| Automation budget utilization | Gauge | Estimated |

Measured vs estimated values are distinguished; no claimed production values until a 4 GB prototype exists.

## Privacy-preserving audit

- Audit events are append-only and do not record credentials or sensitive document contents.
- Sensitive data is redacted from logs by default.
- Audit history is user-accessible and deletable per retention policy.

## Cross-references

- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — audit_events table.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — threat controls.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource budgets.