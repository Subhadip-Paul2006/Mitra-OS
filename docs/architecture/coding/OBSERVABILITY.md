# Observability

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Define observability for coding sessions: session events, tool calls, model calls, file edits, command executions, approvals, failures, and recovery. Include structured logging, metrics, tracing, dashboards, alerts, and audit trails. No telemetry without user consent. No sensitive data in logs. No external telemetry without authorization.

## Event categories

| Category | Events | Retention |
|----------|--------|-----------|
| Session lifecycle | Create, scope, plan, execute, complete, fail, cancel | Session duration + 30 days |
| Tool calls | Read, edit, patch, rename, delete | Session duration + 30 days |
| Model calls | Route, prompt, response, tokens, latency | Session duration + 30 days |
| File edits | Before/after checksums, affected files | Session duration + 90 days |
| Command executions | Command, exit code, duration, output hash | Session duration + 90 days |
| Approvals | Action, scope, decision, user | Session duration + 1 year |
| Failures | Error type, context, recovery action | Session duration + 1 year |
| Recovery | Checkpoint restore, rollback, partial rollback | Session duration + 1 year |

## Metrics

| Metric | Meaning | Alert threshold |
|--------|---------|-----------------|
| Session duration | Time from create to terminal state | > 2 hours |
| Loop iterations | Iterations per session | > budget |
| Failure rate | Failed sessions per total | > 20% |
| Approval rate | Approved vs requested actions | N/A (informational) |
| Token usage | Tokens per session | > budget |
| Command timeouts | Timed-out commands per session | > 5 |

## Logging rules

- Structured JSON logs.
- No secrets, credentials, or personal data in logs.
- Command output hashed, not stored verbatim when sensitive.
- Logs retained per event category table.
- Log rotation with size limits.
- No external telemetry without explicit user authorization.

## Audit trail

- Every consequential action logged with: actor, action, scope, timestamp, decision, outcome.
- Approvals recorded with user identity and rationale.
- File edits include before/after checksums.
- Audit trail append-only; tamper-evident.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [AUDIT_AND_OBSERVABILITY.md](AUDIT_AND_OBSERVABILITY.md) — Phase 08 audit architecture (if exists).
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — command execution events.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — recovery events.
- docs/security/PERMISSION_MODEL.md — permission gate.

## Documentation-only boundary

No observability system exists. No logging, metrics, tracing, dashboards, or audit trail is implemented. All concepts are proposed contracts inside Markdown only.
