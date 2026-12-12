# Phase 06 handover — Universal Connector Architecture, MCP, OAuth and Offline Synchronization

**Date:** 2026-12-10. **Execution mode:** documentation only. **Status: PASS for Phase 06 documentation.**
All 26 connector architecture documents are authored, 12 ADRs are PROPOSED, 10 Archify interactive artifacts pass validate/deliver/check/browser-check gates, and 315 Mermaid diagrams pass syntax validation (0 failures). No Rust application source, crate, dependency, or runtime behavior is changed by these documents. Phase 07 has not begun.

## Objective and documents

Phase 06 specifies the proposed Mitra Connect subsystem: a universal connector framework for discovering, installing, configuring, connecting and disconnecting integrations with applications and services. Covers connector lifecycle and registry, connector categories and manifests, MCP client architecture with trust boundaries, OAuth 2.0 + PKCE with secure credential storage, Google Calendar/Notepad/Google Maps/YouTube/Gmail/Drive/GitHub/Slack/Telegram connector guidance, browser-assisted connectors, offline synchronization, conflict resolution, connector events, management UX, security, privacy, resource management, failure and recovery, technology feasibility, execution scenarios, requirements traceability, and implementation contract. All connectors remain unimplemented.

**Documentation inventory (26 files under docs/architecture/connectors/):**

1. [INDEX.md](../architecture/connectors/INDEX.md) — directory index and navigation
2. [CONNECTOR_ARCHITECTURE.md](../architecture/connectors/CONNECTOR_ARCHITECTURE.md) — universal connector framework, 14 components, subsystem boundaries, lifecycle states
3. [CONNECTOR_TYPES.md](../architecture/connectors/CONNECTOR_TYPES.md) — six connector categories with feasibility per category
4. [CONNECTOR_MANIFESTS.md](../architecture/connectors/CONNECTOR_MANIFESTS.md) — JSON/TOML manifest schema, validation, integrity, trust classification
5. [CONNECTOR_REGISTRY.md](../architecture/connectors/CONNECTOR_REGISTRY.md) — registry state machine, capability discovery, trust levels, disable/disconnect/revoke/delete distinctions
6. [MCP_ARCHITECTURE.md](../architecture/connectors/MCP_ARCHITECTURE.md) — MCP client lifecycle, connection/invocation sequences, transport compatibility, trust boundary
7. [OAUTH_AND_CREDENTIALS.md](../architecture/connectors/OAUTH_AND_CREDENTIALS.md) — auth code + PKCE, refresh, revocation, account isolation, secure storage evaluation
8. [GOOGLE_CALENDAR.md](../architecture/connectors/GOOGLE_CALENDAR.md) — offline-first calendar, sync token workflow, conflict decision tree, recurring events
9. [NOTEPAD_AND_LOCAL_NOTES.md](../architecture/connectors/NOTEPAD_AND_LOCAL_NOTES.md) — Notepad as editor vs files as storage vs SQLite scheduler, notes-to-reminder flow
10. [GOOGLE_MAPS.md](../architecture/connectors/GOOGLE_MAPS.md) — URL/API/offline/alternative separation, route sequence, location consent
11. [YOUTUBE.md](../architecture/connectors/YOUTUBE.md) — discovery, authorized transcript, quota, no DRM circumvention
12. [GMAIL_AND_DRIVE.md](../architecture/connectors/GMAIL_AND_DRIVE.md) — read/write separation, explicit approval for send/upload, attachment safety
13. [GITHUB_SLACK_TELEGRAM.md](../architecture/connectors/GITHUB_SLACK_TELEGRAM.md) — per-connector auth/rate-limit/webhook/offline comparison, notification sequences
14. [BROWSER_CONNECTORS.md](../architecture/connectors/BROWSER_CONNECTORS.md) — browser adapter boundaries, prompt injection/SSRF/download safety, no CAPTCHA/MFA bypass
15. [OFFLINE_SYNCHRONIZATION.md](../architecture/connectors/OFFLINE_SYNCHRONIZATION.md) — sync state machine, mutation queue, conflict workflow, multi-device scenario, idempotency
16. [CONFLICT_RESOLUTION.md](../architecture/connectors/CONFLICT_RESOLUTION.md) — conflict categories, authoritative system per data type, version identifiers, last-write-wins prohibition
17. [CONNECTOR_EVENTS.md](../architecture/connectors/CONNECTOR_EVENTS.md) — event contract, examples, delivery guarantees, quiet hours, audit records
18. [CONNECTOR_MANAGEMENT_UX.md](../architecture/connectors/CONNECTOR_MANAGEMENT_UX.md) — onboarding and removal journeys, disable/disconnect/revoke/delete table
19. [CONNECTOR_SECURITY.md](../architecture/connectors/CONNECTOR_SECURITY.md) — threat-to-control matrix (15 threats), trust boundary diagram, deterministic controls
20. [CONNECTOR_PRIVACY.md](../architecture/connectors/CONNECTOR_PRIVACY.md) — connector-to-memory lifecycle, data classifications, retention, revocation/deletion propagation
21. [RESOURCE_MANAGEMENT.md](../architecture/connectors/RESOURCE_MANAGEMENT.md) — resource profile table (4/8/16 GB), admission flow, degradation under pressure
22. [FAILURE_AND_RECOVERY.md](../architecture/connectors/FAILURE_AND_RECOVERY.md) — 12 failure scenarios, detection/recovery, user-visible status, error classifications
23. [TECHNOLOGY_FEASIBILITY.md](../architecture/connectors/TECHNOLOGY_FEASIBILITY.md) — comparison matrix for 17 technologies, all UNVERIFIED
24. [EXECUTION_SCENARIOS.md](../architecture/connectors/EXECUTION_SCENARIOS.md) — 20 end-to-end scenarios with Mermaid sequence diagrams
25. [REQUIREMENTS_TRACEABILITY.md](../architecture/connectors/REQUIREMENTS_TRACEABILITY.md) — 54 requirements (MITRA-CONN* through MITRA-CONNPERF*) mapped to docs/subsystems/tests/acceptance
26. [IMPLEMENTATION_CONTRACT.md](../architecture/connectors/IMPLEMENTATION_CONTRACT.md) — module boundaries, illustrative Rust traits, manifest contract, MCP transport abstraction, invariants, M1–M16 ordering

## Design decisions

**ADRs (12, all PROPOSED):** [ADR-0068](../decisions/ADR-0068.md) hybrid connectors; [ADR-0069](../decisions/ADR-0069.md) connector isolation; [ADR-0070](../decisions/ADR-0070.md) OAuth credential handling; [ADR-0071](../decisions/ADR-0071.md) Google Calendar local-first sync; [ADR-0072](../decisions/ADR-0072.md) offline mutation queues; [ADR-0073](../decisions/ADR-0073.md) connector manifest format; [ADR-0074](../decisions/ADR-0074.md) permission model; [ADR-0075](../decisions/ADR-0075.md) MCP trust boundaries; [ADR-0076](../decisions/ADR-0076.md) browser-assisted integration; [ADR-0077](../decisions/ADR-0077.md) caching and retention; [ADR-0078](../decisions/ADR-0078.md) rate-limit management; [ADR-0079](../decisions/ADR-0079.md) resource-aware lifecycle. All remain PROPOSED pending owner authorization for implementation.

**Key design principles:**
- Local-first operation; connectors work offline and sync when network is restored.
- No connector acts without explicit user approval for high-impact actions.
- Credentials stored in Credential Manager / DPAPI, never in logs or AI prompts.
- Third-party MCP servers treated as potentially untrusted; permission gateway mediates every invocation.
- Revocation clears tokens and cache; revoked connectors cannot act via cached credentials.
- Last-write-wins is prohibited for consequential records; conflicts surface to the user.
- All resource budgets UNBENCHMARKED; all provider/API claims UNVERIFIED.

## Visualization evidence

The [visual index](../architecture/visuals/phase-06/INDEX.md) lists 10 interactive Archify artifacts (8 architecture + 2 explainer), adjacent JSON specifications, and receipts. All artifacts passed validate/deliver/check/browser-check gates with showcase quality profile in final `finalize --browser-check` receipts under `../architecture/visuals/phase-06/`.

**Mermaid inventory:** 315 Mermaid diagrams authored across the repository. `node scripts/validate-mermaid.mjs` reports **315 diagrams, 0 syntax failures**. Syntax passing does not establish semantic correctness.

Perceptual visual review was not performed. No token reduction was measured.

## Graphify and validation

Final AST-only `scripts/graphify-refresh.ps1` run complete: graph.json, graph.html and GRAPH_REPORT.md updated in graphify-out. 2264 nodes, 2663 edges, 240 communities. `.tools/`, secret and health data remain excluded by existing ignore policy.

## Documentation-only boundary

No Rust source, Cargo dependency, crate, or application feature is part of this phase. No OAuth flow executed, no tokens stored, no accounts accessed, no credentials materialized, no live API calls, no MCP servers installed, no browser automation performed. All components explicitly marked unimplemented. All proposed resource budgets UNBENCHMARKED. All provider/API/language claims explicitly marked UNVERIFIED.

## Review, security and resources

Threats reviewed: OAuth token theft, malicious MCP servers, prompt injection through connector data, unauthorized external writes, cross-account data leakage, scope escalation, connector supply-chain compromise, SSRF, local file traversal, Windows reparse points, browser session compromise, webhook spoofing, replay attacks, rate-limit abuse, sensitive cache exposure, connector revocation failures. Proposed controls documented in [CONNECTOR_SECURITY.md](../architecture/connectors/CONNECTOR_SECURITY.md).

Open risks: all provider/API/language claims are UNVERIFIED; no executable prototype exists; 4 GB benchmarks are unbenchmarked; all numerical targets are unbenchmarked; Archify `.html` perceptual review not performed. Architecture readiness is GO for Phase 06 documentation handover; implementation remains NOT AUTHORIZED.

## Remaining limitations and next phase

Phase 06 documentation is complete but unverified by executable prototypes, benchmarks, target-device validation, or external review. These are future implementation/review dependencies, not claims of completed runtime validation.

Unresolved owner decisions: connector crate adoption (none committed), OAuth provider scope strings (must be verified against provider docs), Windows Credential Manager/DPAPI implementation approach, MCP server allowlist defaults, resource budget benchmarking on target hardware, cloud connector provider eligibility.

Future dependencies: Phase 07 implementation requires owner authorization; connector research must be verified before any crate adoption; Windows/MSVC toolchain validation remains open from Phase 01.

Recommended Phase 07 scope: Proactive automation architecture, cross-application rule engine, and deeper browser/MCP integration research. Do not begin automatically.
