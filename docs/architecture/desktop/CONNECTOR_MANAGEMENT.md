# Connector Management — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, OAuth integration, or connector implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed connector manager integrated with Phase 06 connectors architecture: available connectors, connected accounts, permissions, connection status, token expiration, revocation, sync status, errors, data access disclosures. Does not display or log raw credentials.

## Core behaviors

- **Available connectors**: list of connectors the user may connect (calendar, email, etc.).
- **Connected accounts**: list of currently connected accounts with service name.
- **Permissions**: per-connector permissions shown; revocable at any time.
- **Connection status**: connected / disconnected / error / expired per account.
- **Token expiration**: expiration shown where applicable; renewal requires user action.
- **Revocation**: user may revoke a connector; revocation confirmed before execution.
- **Sync status**: last sync time and status per connector.
- **Errors**: connector errors shown with dismiss/retry actions.
- **Data access disclosures**: each connector discloses what data it accesses and why.

## Credential handling

- Raw credentials are never displayed or logged.
- Tokens stored per connector policy; not exposed through the UI.
- Revocation removes access immediately where technically feasible.

## Error states

- Connector disconnected: "Disconnected" with reconnect action.
- Token expired: "Token expired" with reauthorize action.
- Sync error: error details shown with retry action.
- Revocation failed: "Revocation failed" with retry action.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Phase 06 Connectors Architecture](../../connectors/INDEX.md) — baseline (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
