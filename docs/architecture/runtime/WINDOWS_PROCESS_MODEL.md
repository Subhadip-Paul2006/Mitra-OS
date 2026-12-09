# Windows process and session model

**Status: PROPOSED.** Default topology is an ordinary-user Mitra Core process plus session-bound UI/audio. A service and privileged helper are optional future designs, disabled until need, threat review and validation. [Interactive deployment view](../visuals/phase-02/windows-deployment.html).

| Process | Session and privilege | Work |
|---|---|---|
| Mitra Core | Logged-in user, ordinary token | Admission, event routing, scheduler coordination, durable state |
| User-session agent | Same interactive session | UI Automation, audio capture, notifications, lock awareness |
| On-demand worker | Same user, constrained process/job | Browser, research, code or heavy inference |
| Optional helper | Separate elevated process after UAC | Narrow allowlisted administrative operations |
| Optional service | Session 0 only if justified | No desktop interaction; authenticated broker only |

```mermaid
flowchart TB
    subgraph Session[Interactive user session]
      CLI[CLI] --> Core[Mitra Core]
      UI[Desktop and voice] --> Core
      Core --> Worker[On-demand worker]
    end
    Core --> Pipe[Authenticated local IPC]
    Pipe -. optional .-> Helper[Elevated helper]
    Pipe -. optional .-> Service[Session 0 service]
```

Arrows show proposed process communication. A service must never assume it can interact with the logged-in desktop. Multiple Windows users require separate user data and access controls; cross-user pipe access is denied by default. Locked sessions suspend UI Automation and audio capture where required; durable local scheduling can continue only if the chosen startup model supports it. Sleep/hibernation requires clock reconciliation on resume.

```mermaid
flowchart LR
    User[Ordinary user] --> Core[Core user token]
    Core --> Worker[Worker same or narrower token]
    Core --> Gate{Policy and explicit consent}
    Gate --> UAC[Windows elevation]
    UAC --> Helper[Allowlisted helper]
```

Compare startup choices before implementation: Startup app is simple but needs login; per-user Task Scheduler can support triggers but needs careful user/session configuration; a service supports pre-login coordination but adds Session 0, install and attack surface; a user-session background process is the default candidate. No Windows service has been created.

```mermaid
sequenceDiagram
    participant Windows
    participant Core
    participant Session as Session agent
    Windows->>Core: User login or configured trigger
    Core->>Core: Load config and recover state
    Core->>Session: Bind matching session
    Windows->>Session: Lock or unlock event
    Session->>Core: Capability availability
    Windows->>Core: Shutdown or sleep signal
    Core->>Core: Persist and stop by deadline
```

```mermaid
stateDiagram-v2
    [*] --> Dormant
    Dormant --> Starting: admitted capability
    Starting --> Active: handshake and lease
    Active --> Stopping: idle, cancel or pressure
    Stopping --> Dormant: exited and handles closed
    Active --> Failed: crash or timeout
    Failed --> Dormant: bounded cleanup
```

An installation on D: is supported by design, but Windows-managed profile, credential, temporary, update or log files may remain on C: according to Windows and installer choices. Future tests must cover path ACLs, reparse points, removable drives, UAC, session lock, multiple users, restart and sleep. See [IPC](IPC_PROTOCOL.md), [security](RUNTIME_SECURITY.md) and [ADR-0022](../../decisions/ADR-0022.md).
