# Configuration architecture

**Status: PROPOSED.** Configuration is typed, versioned TOML without embedded secrets. Deterministic precedence, lowest to highest: built-in defaults → signed/ACL-protected installation settings → user settings → authorized project settings → allowlisted environment overrides → session overrides. Higher layers cannot weaken global security invariants or expand permissions.

```mermaid
flowchart LR
    Default[Built-in defaults] --> Install[Installation]
    Install --> User[User]
    User --> Project[Authorized project]
    Project --> Env[Allowlisted environment]
    Env --> Session[Session]
    Session --> Validate[Validate effective snapshot]
```

Proposed top-level sections: `schema_version`, `profile`, `runtime`, `permissions`, `connectors`, `providers`, `voice`, `storage`, `logging`. Entries hold secret **references**, not values. A per-user credential store protected with Windows DPAPI is a candidate; validate multi-user, backup and migration behavior before selection. Unknown keys are warnings unless security-sensitive; unknown schema version or invalid security policy blocks effectful startup.

```mermaid
sequenceDiagram
    participant Boot
    participant Layers
    participant Validator
    participant Core
    Boot->>Layers: Read ordered sources
    Layers-->>Boot: Merged candidate with provenance
    Boot->>Validator: Check schema, bounds, policy
    Validator-->>Boot: Valid snapshot or errors
    Boot->>Core: Publish immutable snapshot
```

```mermaid
flowchart TD
    Change[Config file changed] --> Parse[Parse candidate]
    Parse --> Valid{Valid and safe?}
    Valid -->|no| Retain[Keep last good snapshot; alert]
    Valid -->|yes| Restart{Restart-only field?}
    Restart -->|yes| Pending[Record pending restart]
    Restart -->|no| Swap[Atomic snapshot swap]
```

Atomic writes use temporary file, flush, replace and backup under appropriate ACLs; failure retains last good state. Hot reload is limited to logging levels, safe queue caps and optional capability enablement after validation. Identity, pipe ACL, secret backend, storage path and privilege changes require restart. Migration creates a backup, transforms a candidate and commits only after validation.

```mermaid
flowchart TD
    Load[Load config] --> Valid{Valid?}
    Valid -->|yes| Ready[Ready]
    Valid -->|no| Last{Last known good?}
    Last -->|yes| Degraded[Use last good; disable changed effects]
    Last -->|no| Safe[Safe mode: status and repair only]
```

Future acceptance: precedence conflicts, malicious project config, tampering, atomic-update crash, migration rollback, hot-reload race and DPAPI migration tests. See [security](RUNTIME_SECURITY.md), [registry](SUBSYSTEM_REGISTRY.md) and [ADR-0024](../../decisions/ADR-0024.md).
