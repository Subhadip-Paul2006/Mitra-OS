# Crash Diagnostics — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No crash reporting implementation, diagnostic bundle generation, or log collection is performed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed crash handling and diagnostics architecture for the Mitra OS desktop application: crash detection, error reporting, diagnostic bundles, privacy redaction, local logs, safe restart, recovery UI, support export. Does not collect secrets in diagnostic reports.

## Core behaviors

- **Crash detection**: application detects unexpected termination; on next launch offers crash diagnostics.
- **Error reporting**: crash report generated locally; user chooses whether to send.
- **Diagnostic bundles**: bundle includes logs, version, state; excludes secrets and health data unless user explicitly includes.
- **Privacy redaction**: diagnostic bundles redact secrets, credentials, tokens, health data before export.
- **Local logs**: logs retained locally; log level user-configurable.
- **Safe restart**: application restarts to last-known-safe state after crash.
- **Recovery UI**: user prompted to recover or start fresh after crash.
- **Support export**: user may export diagnostic bundle for support; export reviewed before sending.

## Secrets protection

- No secrets, credentials, tokens, or health data collected in diagnostic reports by default.
- User may review diagnostic bundle before export.
- User may redact additional content before sending.

## Error states

- Crash on startup: safe mode offered; user may reset settings.
- Diagnostic bundle generation failure: "Diagnostics unavailable" with dismiss action.
- Export failure: "Export failed" with retry action.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Application Lifecycle](APPLICATION_LIFECYCLE.md)
- [Settings](SETTINGS.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Health Data Vault](../../health/HEALTH_DATA_VAULT.md) — health data isolation (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
