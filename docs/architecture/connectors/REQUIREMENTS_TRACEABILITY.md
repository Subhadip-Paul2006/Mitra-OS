# Requirements Traceability

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define stable requirement identifiers for the connector ecosystem, mapped to product requirements, architecture documents, responsible subsystems, visualizations, future implementation milestones, future tests, acceptance criteria, and verification status. All requirements remain UNIMPLEMENTED and UNVERIFIED.

## Requirement identifier scheme

| Prefix | Domain |
|--------|--------|
| MITRA-CONN | Universal connector framework |
| MITRA-MCP | Model Context Protocol |
| MITRA-OAUTH | OAuth and credential management |
| MITRA-GCAL | Google Calendar |
| MITRA-NOTES | Notepad and local notes |
| MITRA-MAPS | Google Maps |
| MITRA-YT | YouTube |
| MITRA-GMAIL | Gmail |
| MITRA-DRIVE | Google Drive |
| MITRA-SYNC | Offline synchronization |
| MITRA-CONNSEC | Connector security |
| MITRA-CONNPERF | Connector resource management |

## Requirements matrix

| ID | Product requirement | Architecture doc | Responsible subsystem | Visualization | Future milestone | Future test | Acceptance criteria | Verification |
|----|---------------------|------------------|-----------------------|---------------|------------------|-------------|---------------------|--------------|
| MITRA-CONN-001 | Connectors optional and independently configurable | CONNECTOR_ARCHITECTURE.md | Mitra Connect | phase-06 connector architecture | M1 connector framework | Connector enable/disable test | Connector can be enabled/disabled without affecting Core | UNVERIFIED |
| MITRA-CONN-002 | Every external action passes through authorization gateway | CONNECTOR_ARCHITECTURE.md, CONNECTOR_SECURITY.md | Permission Gateway | phase-06 connector security | M2 authorization gateway | Authorization denial test | Unauthorized action rejected | UNVERIFIED |
| MITRA-CONN-003 | Read and write permissions separate | CONNECTOR_ARCHITECTURE.md, ADR-0074 | Permission Gateway | phase-06 connector architecture | M2 authorization gateway | Read/write separation test | Read does not imply write | UNVERIFIED |
| MITRA-CONN-004 | High-impact actions require explicit approval | CONNECTOR_ARCHITECTURE.md, CONNECTOR_SECURITY.md | Permission Gateway | phase-06 connector security | M2 authorization gateway | Approval gate test | Send email/delete requires approval | UNVERIFIED |
| MITRA-CONN-005 | Credentials never in logs or AI prompts | OAUTH_AND_CREDENTIALS.md, CONNECTOR_SECURITY.md | Credential Broker | phase-06 OAuth credential architecture | M3 credential broker | Credential leakage test | No credentials in logs/prompts | UNVERIFIED |
| MITRA-CONN-006 | Revocation stops future authorized access | OAUTH_AND_CREDENTIALS.md, CONNECTOR_REGISTRY.md | Connector Manager | phase-06 connector lifecycle | M4 connector lifecycle | Revocation test | Revoked connector cannot act | UNVERIFIED |
| MITRA-CONN-007 | Offline operation distinct from live sync | OFFLINE_SYNCHRONIZATION.md, GOOGLE_CALENDAR.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Offline write test | Offline write queued, synced on restore | UNVERIFIED |
| MITRA-CONN-008 | Local caches have freshness and retention policies | OFFLINE_SYNCHRONIZATION.md, CONNECTOR_PRIVACY.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Cache TTL test | Expired cache entries evicted | UNVERIFIED |
| MITRA-CONN-009 | External content treated as untrusted | CONNECTOR_SECURITY.md | All adapters | phase-06 connector security | M2 authorization gateway | Untrusted content test | External content sanitized | UNVERIFIED |
| MITRA-CONN-010 | Connector failures cannot crash Mitra Core | CONNECTOR_ARCHITECTURE.md, FAILURE_AND_RECOVERY.md | Error Recovery Manager | phase-06 connector architecture | M6 error recovery | Connector crash test | Core survives connector failure | UNVERIFIED |
| MITRA-CONN-011 | Requests require timeouts, cancellation, bounded retries | FAILURE_AND_RECOVERY.md | Error Recovery Manager | phase-06 connector architecture | M6 error recovery | Timeout test | Request times out and retries bounded | UNVERIFIED |
| MITRA-CONN-012 | Rate limits and free-tier restrictions respected | TECHNOLOGY_FEASIBILITY.md, ADR-0078 | Rate Limit Manager | phase-06 connector architecture | M7 rate-limit manager | Rate-limit test | 429 triggers backoff | UNVERIFIED |
| MITRA-CONN-013 | No unauthorized paid service calls | TECHNOLOGY_FEASIBILITY.md | Connector Manager | phase-06 connector architecture | M1 connector framework | Paid-call test | No paid call without authorization | UNVERIFIED |
| MITRA-CONN-014 | Connector data separated by user, account, scope | CONNECTOR_PRIVACY.md, CONNECTOR_SECURITY.md | Credential Broker | phase-06 OAuth credential architecture | M3 credential broker | Cross-account isolation test | Account B cannot read account A data | UNVERIFIED |
| MITRA-CONN-015 | Sensitive information not auto-retained in general memory | CONNECTOR_PRIVACY.md | Mitra Memory | phase-06 connector-to-memory integration | M8 memory integration | Sensitive data test | Sensitive data routes to restricted memory | UNVERIFIED |
| MITRA-CONN-016 | Installation and uninstallation reversible | CONNECTOR_REGISTRY.md, CONNECTOR_MANAGEMENT_UX.md | Connector Manager | phase-06 connector lifecycle | M4 connector lifecycle | Uninstall test | Uninstall removes cache + credentials | UNVERIFIED |
| MITRA-CONN-017 | Disconnected connector not operational via cached credentials | CONNECTOR_REGISTRY.md | Connector Manager | phase-06 connector lifecycle | M4 connector lifecycle | Disconnect test | Disconnected connector cannot act | UNVERIFIED |
| MITRA-MCP-001 | MCP client lifecycle implemented | MCP_ARCHITECTURE.md | MCP Client | phase-06 MCP architecture | M3 MCP client | MCP connect test | MCP server connects and initializes | UNVERIFIED |
| MITRA-MCP-002 | MCP server discovery and tool discovery | MCP_ARCHITECTURE.md | MCP Client | phase-06 MCP architecture | M3 MCP client | MCP discovery test | Tools/resources/prompts listed | UNVERIFIED |
| MITRA-MCP-003 | MCP tool invocation with permission check | MCP_ARCHITECTURE.md, CONNECTOR_SECURITY.md | MCP Client + Permission Gateway | phase-06 MCP architecture | M3 MCP client | MCP tool call test | Tool invocation checked by gateway | UNVERIFIED |
| MITRA-MCP-004 | Third-party MCP servers treated as untrusted | MCP_ARCHITECTURE.md, ADR-0075 | MCP Client | phase-06 MCP architecture | M3 MCP client | Untrusted server test | Untrusted server restricted | UNVERIFIED |
| MITRA-MCP-005 | MCP timeouts and cancellation | MCP_ARCHITECTURE.md | MCP Client | phase-06 MCP architecture | M3 MCP client | MCP timeout test | Long tool invocation cancellable | UNVERIFIED |
| MITRA-MCP-006 | MCP tool result validation | MCP_ARCHITECTURE.md | MCP Client | phase-06 MCP architecture | M3 MCP client | MCP result test | Invalid result shape rejected | UNVERIFIED |
| MITRA-OAUTH-001 | OAuth authorization code with PKCE | OAUTH_AND_CREDENTIALS.md, ADR-0070 | OAuth Manager | phase-06 OAuth credential architecture | M3 OAuth manager | PKCE flow test | Authorization code + PKCE completes | UNVERIFIED |
| MITRA-OAUTH-002 | Local callback handling with state validation | OAUTH_AND_CREDENTIALS.md | OAuth Manager | phase-06 OAuth credential architecture | M3 OAuth manager | State validation test | Mismatched state rejected | UNVERIFIED |
| MITRA-OAUTH-003 | Refresh token rotation where supported | OAUTH_AND_CREDENTIALS.md | OAuth Manager | phase-06 OAuth credential architecture | M3 OAuth manager | Refresh test | Refresh token rotated | UNVERIFIED |
| MITRA-OAUTH-004 | Scope minimization | OAUTH_AND_CREDENTIALS.md, ADR-0074 | OAuth Manager | phase-06 OAuth credential architecture | M3 OAuth manager | Scope test | Only needed scopes requested | UNVERIFIED |
| MITRA-OAUTH-005 | Token expiry and revocation | OAUTH_AND_CREDENTIALS.md | OAuth Manager | phase-06 OAuth credential architecture | M3 OAuth manager | Revocation test | Revoked token cleared locally | UNVERIFIED |
| MITRA-OAUTH-006 | Multi-account isolation | OAUTH_AND_CREDENTIALS.md | Credential Broker | phase-06 OAuth credential architecture | M3 credential broker | Multi-account test | Accounts isolated | UNVERIFIED |
| MITRA-GCAL-001 | View calendars and list events | GOOGLE_CALENDAR.md | Google Calendar Connector | phase-06 Google Calendar sync | M9 calendar connector | Calendar list test | Calendars listed | UNVERIFIED |
| MITRA-GCAL-002 | Create/edit/delete events with authorization | GOOGLE_CALENDAR.md | Google Calendar Connector | phase-06 Google Calendar sync | M9 calendar connector | Event CRUD test | Event created/edited/deleted with approval | UNVERIFIED |
| MITRA-GCAL-003 | Offline event creation, sync later | GOOGLE_CALENDAR.md, OFFLINE_SYNCHRONIZATION.md | Sync Engine + Calendar Manager | phase-06 offline synchronization | M5 sync engine | Offline event test | Offline event queued and synced | UNVERIFIED |
| MITRA-GCAL-004 | Incremental sync with sync tokens | GOOGLE_CALENDAR.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Incremental sync test | Sync uses syncToken | UNVERIFIED |
| MITRA-GCAL-005 | Conflict resolution for calendar changes | GOOGLE_CALENDAR.md, CONFLICT_RESOLUTION.md | Sync Engine | phase-06 Google Calendar sync | M5 sync engine | Conflict test | Conflict surfaced to user | UNVERIFIED |
| MITRA-NOTES-001 | Open Notepad and read/write local notes | NOTEPAD_AND_LOCAL_NOTES.md | Native Application Adapter | phase-06 connector architecture | M10 native adapter | Notepad test | Notepad opens, note read/written | UNVERIFIED |
| MITRA-NOTES-002 | Convert note to reminder with confirmation | NOTEPAD_AND_LOCAL_NOTES.md, CONNECTOR_EVENTS.md | Notes Adapter + Scheduler | phase-06 connector events | M11 connector events | Note-to-reminder test | Reminder created only on confirmation | UNVERIFIED |
| MITRA-MAPS-001 | Open Google Maps URL with location consent | GOOGLE_MAPS.md | Maps Connector | phase-06 connector architecture | M12 maps connector | Maps URL test | Map URL opened with consent | UNVERIFIED |
| MITRA-YT-001 | Find tutorial video via YouTube search | YOUTUBE.md | YouTube Connector | phase-06 connector architecture | M13 YouTube connector | YouTube search test | Tutorial results returned | UNVERIFIED |
| MITRA-GMAIL-001 | Read authorized email | GMAIL_AND_DRIVE.md | Gmail Connector | phase-06 connector architecture | M14 Gmail connector | Gmail read test | Authorized email read | UNVERIFIED |
| MITRA-GMAIL-002 | Draft and send email with explicit approval | GMAIL_AND_DRIVE.md | Gmail Connector | phase-06 connector architecture | M14 Gmail connector | Gmail send test | Email sent only on approval | UNVERIFIED |
| MITRA-DRIVE-001 | Search and read Drive documents | GMAIL_AND_DRIVE.md | Drive Connector | phase-06 connector architecture | M15 Drive connector | Drive search test | Documents listed | UNVERIFIED |
| MITRA-SYNC-001 | Read-through caching | OFFLINE_SYNCHRONIZATION.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Cache test | Cache miss fetched from source | UNVERIFIED |
| MITRA-SYNC-002 | Idempotent mutation replay | OFFLINE_SYNCHRONIZATION.md, ADR-0072 | Sync Engine | phase-06 offline synchronization | M5 sync engine | Idempotency test | Duplicate replay deduplicated | UNVERIFIED |
| MITRA-SYNC-003 | Conflict detection and resolution | OFFLINE_SYNCHRONIZATION.md, CONFLICT_RESOLUTION.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Conflict test | Conflict detected and resolved | UNVERIFIED |
| MITRA-CONNSEC-001 | Threat-to-control matrix defined | CONNECTOR_SECURITY.md | Connector Manager | phase-06 connector security | M2 authorization gateway | Threat model review | Threats mapped to controls | UNVERIFIED |
| MITRA-CONNSEC-002 | OAuth token theft mitigated | OAUTH_AND_CREDENTIALS.md, CONNECTOR_SECURITY.md | Credential Broker | phase-06 OAuth credential architecture | M3 credential broker | Token theft test | Tokens in secure storage | UNVERIFIED |
| MITRA-CONNSEC-003 | MCP trust classification | MCP_ARCHITECTURE.md, ADR-0075 | MCP Client | phase-06 MCP architecture | M3 MCP client | MCP trust test | Untrusted server restricted | UNVERIFIED |
| MITRA-CONNPERF-001 | Resource profiles defined (4/8/16 GB) | RESOURCE_MANAGEMENT.md | Connector Manager | phase-06 connector architecture | M1 connector framework | Profile test | Connector fits profile budget | UNBENCHMARKED |
| MITRA-CONNPERF-002 | Lazy connector activation | RESOURCE_MANAGEMENT.md, ADR-0079 | Connector Manager | phase-06 connector architecture | M1 connector framework | Lazy activation test | Connector starts on demand | UNBENCHMARKED |
| MITRA-CONNPERF-003 | Bounded sync concurrency | RESOURCE_MANAGEMENT.md | Sync Engine | phase-06 offline synchronization | M5 sync engine | Concurrency test | Sync concurrency bounded per profile | UNBENCHMARKED |

## Verification status legend

- UNVERIFIED: requirement specified but not validated by executable tests.
- UNBENCHMARKED: resource/performance requirement specified but not measured.

All requirements are documentation-only; no implementation or test code exists.
