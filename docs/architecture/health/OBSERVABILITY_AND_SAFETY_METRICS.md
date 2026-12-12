# Observability and Safety Metrics — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED. All metrics are proposed future instrumentation points with UNVERIFIED thresholds.

## Purpose

Define proposed observability and safety metrics for Mitra Health: audit logging, safety-event recording, error telemetry, and resource metrics. Metrics are proposed instrumentation points only; no metrics are collected, no thresholds are verified, and no dashboards are built in this phase.

## Metric categories

| # | Category | Purpose |
|---|----------|---------|
| 1 | Health audit | All health data access, modification, deletion, sharing |
| 2 | Safety events | Refusals, escalations, incident records, abstentions |
| 3 | Error telemetry | Failures, retries, timeouts, circuit-breaker trips |
| 4 | Resource metrics | Memory, CPU, disk, queue depth for health components |
| 5 | User-action metrics | Consent grants/revocations, confirmations, deletions |
| 6 | Model-output metrics | Source-provenance coverage, uncertainty labels, unsupported-claim flags |

## Health audit log events (proposed)

| # | Event | When recorded | Example fields |
|---|-------|---------------|----------------|
| 1 | Health record read | User reads own health record | record_id, user_id, timestamp, component |
| 2 | Health record write | User enters or modifies health data | record_id, field, user_id, timestamp |
| 3 | Health record deletion | User deletes health data | record_id, user_id, timestamp, scope |
| 4 | Health data sharing | User shares health data with caregiver | record_id, caregiver_id, scope, expiry |
| 5 | Consent granted | User grants consent for health processing | consent_type, scope, timestamp |
| 6 | Consent revoked | User revokes consent | consent_type, scope, timestamp |
| 7 | Caregiver access | Caregiver accesses shared health data | caregiver_id, record_id, timestamp |
| 8 | Emergency request | User reports emergency symptom | symptom, severity, timestamp, guidance_provided |
| 9 | Refusal | Safety engine refuses a request | request_category, refusal_reason, timestamp |
| 10 | Escalation | Safety engine escalates to human/professional | request_category, escalation_reason, timestamp |

## Safety-event metrics (proposed)

| # | Metric | Description | Proposed threshold (UNVERIFIED) |
|---|--------|-------------|---------------------------------|
| 1 | Refusals per request category | Count of safety refusals by category | None — audit only |
| 2 | Escalations per request category | Count of safety escalations by category | None — audit only |
| 3 | Safety incidents | Count of recorded safety incidents | None — audit only |
| 4 | Abstentions | Count of abstentions when classifier unavailable | None — audit only |
| 5 | Unsupported-claim flags | Count of model outputs flagged as unsupported | None — audit only |
| 6 | Low-confidence OCR flags | Count of document extractions below confidence threshold | None — audit only |

All safety-event metric thresholds are UNVERIFIED and require clinical safety review.

## Resource metrics (proposed)

| # | Metric | Description | Proposed threshold (UNVERIFIED) |
|---|--------|-------------|---------------------------------|
| 1 | Health vault memory usage | Memory used by decrypted health data in use | None — UNBENCHMARKED |
| 2 | Health vault disk usage | Disk used by encrypted health vault | None — UNBENCHMARKED |
| 3 | Health reminder queue depth | Pending reminders awaiting delivery | None — UNBENCHMARKED |
| 4 | Health component load time | Time to initialize health components | None — UNBENCHMARKED |
| 5 | Health operation latency | P50/P95 latency of health read/write operations | None — UNBENCHMARKED |

All resource budgets and thresholds are UNBENCHMARKED; target-device validation required.

## User-action metrics (proposed)

| # | Metric | Description |
|---|--------|-------------|
| 1 | Consent grants/revocations | Count by consent type |
| 2 | Medication reminders created | Count of user-entered reminders |
| 3 | Medication reminders missed | Count of reminders not acknowledged |
| 4 | Appointment reminders created | Count of user-entered appointment reminders |
| 5 | Symptom journal entries | Count of user-entered symptom observations |
| 6 | Health data deletions | Count of user-initiated deletions |
| 7 | Caregiver access grants | Count of active caregiver grants |

## Model-output metrics (proposed)

| # | Metric | Description |
|---|--------|-------------|
| 1 | Source-provenance coverage | Percentage of retrieved health info with provenance |
| 2 | Uncertainty labels | Percentage of responses carrying uncertainty communication |
| 3 | Unsupported-claim flags | Count of responses flagged as unsupported claims |
| 4 | Citation-verification failures | Count of citations failing verification |

## Error telemetry (proposed)

| # | Metric | Description |
|---|--------|-------------|
| 1 | Health component failures | Count of component initialization or runtime failures |
| 2 | Health operation retries | Count of retried health operations |
| 3 | Health operation timeouts | Count of timed-out health operations |
| 4 | Circuit-breaker trips | Count of circuit-breaker activations |
| 5 | Encryption/decryption failures | Count of failed vault crypto operations |

## Integration with existing observability

- **Phase 02 Core**: audit logging, cancellation ownership, task lifecycle.
- **Phase 04 Memory**: memory audit, memory admission pipeline.
- **Phase 08 Automation**: automation metrics, notification delivery metrics.

## Observability principles

1. **Audit everything.** All health data access, modification, deletion, sharing, and consent changes are audited.
2. **No personal health data in metrics.** Metrics are counts and timestamps; health record contents are not logged in metrics.
3. **Fail-closed instrumentation.** When observability is unavailable, health components fail closed (deny access / abstain from action).
4. **Local-only telemetry.** Telemetry stays on device unless explicit user consent is given for transmission.
5. **No false metrics claims.** No reliability or performance claims are made without benchmarks.

## Documentation-only boundary

Observability and safety metrics are proposed architecture documentation. No metrics are collected, no dashboards are built, no thresholds are verified. Implementation requires explicit owner authorization and clinical safety review.

## Open decisions

- Metric collection backend (local storage vs. transmission) — UNVERIFIED; requires user consent for any transmission.
- Threshold values for all metrics — UNVERIFIED; require clinical safety review and target-device benchmarking.
- Alerting rules for safety events — UNVERIFIED; require clinical safety review.
- Retention period for audit logs — UNVERIFIED; requires regulatory review.
