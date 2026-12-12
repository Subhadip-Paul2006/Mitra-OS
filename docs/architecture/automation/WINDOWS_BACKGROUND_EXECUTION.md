# Windows Background Execution

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Evaluate Windows background execution options and document the lifecycle. No background execution is guaranteed while the device is powered off, and a sleeping or powered-off computer cannot execute local tasks.

## Options evaluated

| Option | Runs after logout | Notes |
|--------|-------------------|-------|
| Tray process | No | User-session only; simplest trust boundary |
| User-session worker | No | Runs while the user is logged in |
| Windows service | Yes | Session 0; no direct UI access; heavier installation |
| Windows Task Scheduler | Configurable | Depends on task settings; no guarantee while powered off |
| Startup registration | Only if logged in | Starts with user session |
| Hybrid architecture | Partial | Task Scheduler wakes the worker; tray process executes |

The hybrid architecture is the recommendation, with the explicit caveat that none of these options executes while powered off.

## Lifecycle events

| Event | Expected automation behavior |
|-------|------------------------------|
| Startup | Scheduler reconciles durable state |
| Shutdown | In-flight work reaches safe points where feasible |
| User login | Session worker starts; queued tasks re-admitted |
| Logout | Session tasks pause; nothing runs without a session |
| Session lock | Session continues; notifications respect lock state |
| Sleep | No local execution |
| Hibernate | No local execution |
| Resume | Missed-run policy applied |
| System restart | Restart reconciliation runs |
| Power loss | Durable state recovered on next boot |
| Network disconnection | Offline behavior applies |

## Functions requiring an active user session

Desktop notifications, tray interaction, voice capture, browser interaction, and interactive approvals all require an active user session. A service-only design cannot provide them.

## Lifecycle diagram

```mermaid
stateDiagram-v2
    [*] --> Asleep : sleep or hibernate
    Asleep --> Resumed : wake or resume
    Resumed --> Reconciling : scheduler restart
    Reconciling --> Running : state recovered
    Running --> Asleep : sleep requested
    Running --> PoweredOff : shutdown or power loss
    PoweredOff --> Reconciling : next boot
    Reconciling --> Running : recovery complete
```

## Cross-references

- [DURABLE_SCHEDULER.md](DURABLE_SCHEDULER.md) — wake and missed-run policy.
- [PERSISTENCE_AND_RECOVERY.md](PERSISTENCE_AND_RECOVERY.md) — durable state.
- [OFFLINE_AUTOMATION.md](OFFLINE_AUTOMATION.md) — offline behavior.
- [TECHNOLOGY_FEASIBILITY.md](TECHNOLOGY_FEASIBILITY.md) — platform research.