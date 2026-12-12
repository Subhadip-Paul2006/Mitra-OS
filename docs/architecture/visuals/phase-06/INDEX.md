# Phase 06 Visual Artifacts

This directory holds the Archify-generated visual artifacts for Phase 06 (Universal Connector Architecture, MCP, OAuth, Application Integration and Offline Synchronization). Every artifact is documentation only — no runtime, no Rust source, no OAuth flow, no live API calls are implemented.

## Artifact index

| # | Artifact | Type | Source doc | Gates |
|---|----------|------|------------|-------|
| 1 | [universal-connector-architecture.html](universal-connector-architecture.html) | architecture | CONNECTOR_ARCHITECTURE.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 2 | [mcp-architecture.html](mcp-architecture.html) | architecture | MCP_ARCHITECTURE.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 3 | [oauth-credential-architecture.html](oauth-credential-architecture.html) | architecture | OAUTH_AND_CREDENTIALS.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 4 | [google-calendar-synchronization.html](google-calendar-synchronization.html) | architecture | GOOGLE_CALENDAR.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 5 | [offline-synchronization.html](offline-synchronization.html) | architecture | OFFLINE_SYNCHRONIZATION.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 6 | [connector-security.html](connector-security.html) | architecture | CONNECTOR_SECURITY.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 7 | [connector-lifecycle.html](connector-lifecycle.html) | architecture | CONNECTOR_REGISTRY.md · CONNECTOR_MANAGEMENT_UX.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 8 | [connector-to-memory-integration.html](connector-to-memory-integration.html) | architecture | CONNECTOR_PRIVACY.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 9 | [cross-application-automation.html](cross-application-automation.html) | explainer | CONNECTOR_EVENTS.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |
| 10 | [execution-scenarios.html](execution-scenarios.html) | explainer | EXECUTION_SCENARIOS.md | validate ✅ · deliver ✅ · check ✅ · browser-check ✅ |

## Source JSON specifications

| # | JSON spec | Status |
|---|-----------|--------|
| 1 | [universal-connector-architecture.architecture.json](universal-connector-architecture.architecture.json) | PASS all 4 gates |
| 2 | [mcp-architecture.architecture.json](mcp-architecture.architecture.json) | PASS all 4 gates |
| 3 | [oauth-credential-architecture.architecture.json](oauth-credential-architecture.architecture.json) | PASS all 4 gates (fixed label routing) |
| 4 | [google-calendar-synchronization.architecture.json](google-calendar-synchronization.architecture.json) | PASS all 4 gates |
| 5 | [offline-synchronization.architecture.json](offline-synchronization.architecture.json) | PASS all 4 gates |
| 6 | [connector-security.architecture.json](connector-security.architecture.json) | PASS all 4 gates |
| 7 | [connector-lifecycle.architecture.json](connector-lifecycle.architecture.json) | PASS all 4 gates |
| 8 | [connector-to-memory-integration.architecture.json](connector-to-memory-integration.architecture.json) | PASS all 4 gates |
| 9 | [cross-application-automation.explainer.json](cross-application-automation.explainer.json) | PASS all 4 gates (fixed duplicate ID) |
| 10 | [execution-scenarios.explainer.json](execution-scenarios.explainer.json) | PASS all 4 gates |

## Boundaries

- All artifacts are proposed architecture only, marked "Proposed design only; not a deployed runtime."
- No OAuth flow is executed; no tokens are stored; no accounts are accessed.
- All provider/API capability claims are UNVERIFIED and UNBENCHMARKED.
- Resource profiles (4 GB / 8 GB / 16 GB+) are unbenchmarked.

## Regeneration

Re-run any spec with:

```powershell
node .tools/archify-sparse/archify/bin/archify.mjs finalize <type> <json> <html> --json --browser-check --quality showcase
```

where `<type>` is `architecture` or `explainer`.
