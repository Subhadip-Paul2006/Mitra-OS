# Phase 06 Connector Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

This directory documents the proposed connector ecosystem for Mitra OS: the universal connector framework, connector manifests and registry, MCP client architecture, OAuth and credential management, native Windows and file integrations, Google Calendar, Maps, YouTube, Gmail and Drive, GitHub, Slack and Telegram, browser-assisted connectors, offline synchronization, conflict resolution, connector events and automation, security and privacy, resource management, failure recovery, management UX, technology feasibility, execution scenarios, requirements traceability, and implementation contract.

## How to read

- Start with [CONNECTOR_ARCHITECTURE.md](CONNECTOR_ARCHITECTURE.md) for the universal connector framework and subsystem boundaries.
- Read [CONNECTOR_TYPES.md](CONNECTOR_TYPES.md) for connector categories (native, REST, MCP, browser-based, event-driven, file-based).
- Read [CONNECTOR_MANIFESTS.md](CONNECTOR_MANIFESTS.md) for the versioned connector manifest schema.
- Read [CONNECTOR_REGISTRY.md](CONNECTOR_REGISTRY.md) for connector registration, discovery and lifecycle.
- Read [MCP_ARCHITECTURE.md](MCP_ARCHITECTURE.md) for Model Context Protocol client design and trust boundaries.
- Read [OAUTH_AND_CREDENTIALS.md](OAUTH_AND_CREDENTIALS.md) for OAuth 2.0 / 2.1 flows and secure storage.
- Read [GOOGLE_CALENDAR.md](GOOGLE_CALENDAR.md) for the Calendar connector and offline-first sync.
- Read [NOTEPAD_AND_LOCAL_NOTES.md](NOTEPAD_AND_LOCAL_NOTES.md) for Windows Notepad and local notes integration.
- Read [GOOGLE_MAPS.md](GOOGLE_MAPS.md) for Maps capabilities and offline fallback.
- Read [YOUTUBE.md](YOUTUBE.md) for YouTube discovery and research workflows.
- Read [GMAIL_AND_DRIVE.md](GMAIL_AND_DRIVE.md) for Gmail and Drive capabilities.
- Read [GITHUB_SLACK_TELEGRAM.md](GITHUB_SLACK_TELEGRAM.md) for GitHub, Slack and Telegram integrations.
- Read [BROWSER_CONNECTORS.md](BROWSER_CONNECTORS.md) for browser-assisted automation boundaries.
- Read [OFFLINE_SYNCHRONIZATION.md](OFFLINE_SYNCHRONIZATION.md) for the shared sync engine and state machine.
- Read [CONFLICT_RESOLUTION.md](CONFLICT_RESOLUTION.md) for conflict detection and resolution.
- Read [CONNECTOR_EVENTS.md](CONNECTOR_EVENTS.md) for connector-to-Tasks event integration.
- Read [CONNECTOR_SECURITY.md](CONNECTOR_SECURITY.md) for the connector threat model and controls.
- Read [CONNECTOR_PRIVACY.md](CONNECTOR_PRIVACY.md) for privacy and memory integration.
- Read [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) for connector resource profiles.
- Read [FAILURE_AND_RECOVERY.md](FAILURE_AND_RECOVERY.md) for failure handling and recovery.
- Read [CONNECTOR_MANAGEMENT_UX.md](CONNECTOR_MANAGEMENT_UX.md) for connector onboarding and removal journeys.
- Read [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) for the technology comparison matrix.
- Read [EXECUTION_SCENARIOS.md](EXECUTION_SCENARIOS.md) for end-to-end connector scenarios.
- Read [REQUIREMENTS_TRACEABILITY.md](REQUIREMENTS_TRACEABILITY.md) for MITRA-CONN-* requirement IDs.
- Read [IMPLEMENTATION_CONTRACT.md](IMPLEMENTATION_CONTRACT.md) for the future implementation contract.

## Companion documents

- [ADRs](../../decisions/INDEX.md) — Phase 06 ADRs (ADR-0068 onward, PROPOSED).
- [Visual index](../visuals/phase-06/INDEX.md) — Mermaid diagrams and Archify artifacts.
- [Phase 04 memory architecture](../memory/INDEX.md) — memory baseline that connectors read/write.
- [Phase 05 voice architecture](../voice/INDEX.md) — voice integration point for connector events.
- [Phase 02 runtime architecture](../runtime/INDEX.md) — Mitra Core, event bus and task lifecycle connectors build on.

## Boundaries

Every component described here is a proposed contract, not implemented code. The connector ecosystem must:

- Keep connectors optional and independently configurable; no connector is required for basic Mitra operation.
- Never grant a connector unrestricted system access; every external action passes through an authorization gateway.
- Separate read permissions from write permissions; high-impact actions require explicit approval.
- Never log credentials or place them in AI prompts; OAuth tokens use appropriate secure storage.
- Treat revocation as effective: revoking a connector stops future authorized access and cached credentials must not keep it operational.
- Distinguish offline operation from live cloud synchronization; local caches have explicit freshness and retention policies.
- Treat external content and MCP tool descriptions as untrusted; tool descriptions are not authoritative security instructions.
- Ensure connector failures cannot crash Mitra Core; requests require timeouts, cancellation and bounded retries.
- Respect rate limits and free-tier restrictions; no unauthorized paid service calls.
- Keep connector data separated by user, account and permission scope; sensitive information must not automatically enter general memory.
- Make installation and uninstallation reversible where feasible.

Local-first, zero-cost, and 4 GB constraints from the [engineering constitution](../../../AGENTS.md) apply throughout.
