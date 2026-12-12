# Connector Manifests

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define a versioned connector manifest schema that describes a connector's identity, capabilities, permissions, authentication, offline behavior, synchronization mode, resource limits, and lifecycle behavior. Conceptual TOML/JSON examples appear inside Markdown only; no runtime manifest files are created unless governance explicitly requires documentation-only registry entries.

## Manifest schema (proposed)

```json
{
  "connector_id": "mitra.connector.google.calendar",
  "name": "Google Calendar",
  "version": "1.0.0",
  "connector_type": "rest_api",
  "supported_platform": ["windows"],
  "capabilities": [
    "view_calendars",
    "list_events",
    "search_events",
    "create_event",
    "edit_event",
    "delete_event",
    "recurring_events",
    "reminders"
  ],
  "required_permissions": [
    "calendar.read",
    "calendar.write"
  ],
  "authentication_method": "oauth2_pkce",
  "offline_capabilities": ["read_cached_events", "create_offline_event"],
  "synchronization_mode": "incremental",
  "data_sensitivity": "personal",
  "rate_limit_policy": {
    "requests_per_day": 1000000,
    "quota_units_per_event": 10
  },
  "required_dependencies": [],
  "network_requirements": ["internet"],
  "resource_limits": {
    "max_ram_mb": 128,
    "max_cpu_percent": 5,
    "cache_size_mb": 50
  },
  "health_checks": ["token_valid", "calendar_list_accessible"],
  "revocation_behavior": "stop_future_access_and_clear_cache",
  "uninstall_behavior": "delete_local_cache_and_revoke_credentials"
}
```

Equivalent conceptual TOML:

```toml
[connector]
id = "mitra.connector.google.calendar"
name = "Google Calendar"
version = "1.0.0"
connector_type = "rest_api"
supported_platform = ["windows"]
authentication_method = "oauth2_pkce"
offline_capabilities = ["read_cached_events", "create_offline_event"]
synchronization_mode = "incremental"
data_sensitivity = "personal"

[capabilities]
list = ["view_calendars", "list_events", "search_events", "create_event", "edit_event", "delete_event", "recurring_events", "reminders"]

[required_permissions]
list = ["calendar.read", "calendar.write"]

[rate_limit_policy]
requests_per_day = 1000000
quota_units_per_event = 10

[resource_limits]
max_ram_mb = 128
max_cpu_percent = 5
cache_size_mb = 50

[revocation_behavior]
action = "stop_future_access_and_clear_cache"

[uninstall_behavior]
action = "delete_local_cache_and_revoke_credentials"
```

## Manifest fields

| Field | Description |
|-------|-------------|
| connector_id | Stable reverse-domain identifier (e.g. `mitra.connector.google.calendar`). |
| name | Human-readable connector name. |
| version | Semantic version of the connector contract. |
| connector_type | One of: `native`, `rest_api`, `mcp`, `browser_based`, `event_driven`, `file_based`. |
| supported_platform | Target platforms (e.g. `windows`). |
| capabilities | List of advertised capabilities. |
| required_permissions | Permission scopes required by the connector. |
| authentication_method | `oauth2_pkce`, `none`, `bearer_token`, `webhook_secret`. |
| offline_capabilities | Capabilities usable without network. |
| synchronization_mode | `incremental`, `full`, `read_only`, `online_only`. |
| data_sensitivity | `public`, `internal`, `personal`, `sensitive`, `medical`, `credential`, `restricted`. |
| rate_limit_policy | Per-provider rate limits and quota units. |
| required_dependencies | External binaries or libraries required. |
| network_requirements | `internet`, `local_only`, `none`. |
| resource_limits | Max RAM, CPU, cache size. |
| health_checks | Capabilities used to verify connector health. |
| revocation_behavior | What happens on credential revocation. |
| uninstall_behavior | What happens on uninstall (cache deletion, revocation). |

## Schema validation

- Manifest must parse as valid JSON or TOML.
- `connector_id` must match reverse-domain pattern and be unique within the registry.
- `connector_type` must be one of the six valid categories.
- `required_permissions` must reference known permission scopes.
- `data_sensitivity` must map to a valid memory domain.
- Resource limits must be within profile budgets (see [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md)).

## Manifest integrity

- Manifests are signed or hash-verified at registration time (future implementation).
- Duplicate connector detection: same `connector_id` cannot register twice.
- Compatibility: manifest `supported_platform` must include the target platform; version must satisfy minimum contract version.
- Trust classification: connectors classified as `trusted`, `restricted`, or `untrusted` based on origin and capabilities.
- Update policy: manifest updates require re-validation and user consent for new permissions.
- Disabled state: connector present but not active; no sync, no events.
- Deprecated state: connector retained for existing instances but not discoverable for new installs.

## Documentation-only boundary

No manifest parser, registry store, signature verification, or runtime manifest files are implemented. The schema is conceptual guidance inside Markdown only.
