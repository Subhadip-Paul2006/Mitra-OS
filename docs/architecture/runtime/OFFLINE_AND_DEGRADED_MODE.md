# Offline and degraded execution

**Status: PROPOSED.** Local stop, notes, reminders and deterministic Windows commands should remain available without internet if their local dependencies are healthy. Previously synchronized calendar data is read-only until reconnection. No consequential online action is queued for later execution without scoped authorization, expiry and a fresh policy check.

| Capability | Offline class | Failure response |
|---|---|---|
| Stop, status, local notes/reminders | Fully offline | Persist locally; fail closed on store corruption |
| Cached calendar view/reminder | Offline with synchronized data | Mark age and avoid remote mutation |
| Basic Windows command | Fully offline if session present | Deny if locked/unavailable |
| Research or connector mutation | Online required | Explain unavailable; no silent deferred effect |
| AI-enhanced planning | Optional enhancement | Deterministic route or explain missing capability |

```mermaid
stateDiagram-v2
    [*] --> Ready
    Ready --> Offline: network lost
    Ready --> Constrained: memory, battery or quota
    Offline --> Recovering: network returns
    Constrained --> Recovering: capacity returns
    Recovering --> Ready: state and auth reconciled
    Recovering --> Offline: network still absent
```

```mermaid
sequenceDiagram
    participant Network
    participant Core
    participant Connect
    participant Store
    Network->>Core: Connectivity restored
    Core->>Connect: Revalidate token and capability
    Connect->>Store: Reconcile sync cursor and conflicts
    Store-->>Core: Safe current state
    Core->>Core: Resume eligible bounded work
```

```mermaid
flowchart TD
    Task[Task needs AI] --> Quota{Verified free route available?}
    Quota -->|yes| Admit[Admit within privacy policy]
    Quota -->|no| Deterministic{Deterministic path?}
    Deterministic -->|yes| Local[Use local path]
    Deterministic -->|no| Explain[Report unavailable]
```

Low memory suspends optional workers; low battery throttles background work; storage failure closes effectful admission; locked session disables UI-bound actions; sleep/hibernation triggers clock and deadline reconciliation; subsystem crash isolates its capability. Recovery requires health checks, current authorization, quotas and resource headroom. See [resources](RESOURCE_MANAGEMENT.md), [recovery](PERSISTENCE_AND_RECOVERY.md) and [connector sync](../../connectors/OFFLINE_SYNC.md). Future acceptance requires each degraded trigger, reconnection conflict and unauthorized deferred-action test.
