# End-to-end execution scenarios

**Status: PROPOSED.** These are design walkthroughs, not observed executions. Each uses the [task lifecycle](TASK_LIFECYCLE.md), [permission gate](RUNTIME_SECURITY.md), [resource manager](RESOURCE_MANAGEMENT.md) and [durable effect protocol](PERSISTENCE_AND_RECOVERY.md). [Interactive scenario explainer](../visuals/phase-02/execution-scenarios.html).

## A. Offline Windows command

“Mitra, open Notepad.” Voice capture needs an unlocked session; the deterministic intent maps to a typed application-launch capability without AI. The gate checks the exact executable and user scope. Failure to launch is reported without guessing success.

```mermaid
sequenceDiagram
    actor User
    participant Voice
    participant Core
    participant Gate
    participant System
    User->>Voice: Open Notepad
    Voice->>Core: Typed intent
    Core->>Gate: Check launch target
    Gate-->>Core: Scoped allow or deny
    Core->>System: Launch if allowed
    System-->>Core: Process result
    Core-->>User: Local feedback
```

## B. Online research

Research is optional and requires network, source constraints, worker memory and verified zero-cost AI quota if analysis uses a provider. Retrieved text is untrusted; source evidence accompanies the answer. Cancellation stops retrieval and analysis within deadlines.

```mermaid
sequenceDiagram
    actor User
    participant Core
    participant Research
    participant Brain
    participant Gate
    User->>Core: Research topic
    Core->>Gate: Check network and data scope
    Core->>Core: Admit worker and deadline
    Core->>Research: Retrieve bounded sources
    Research-->>Core: Sources and provenance
    Core->>Brain: Optional analysis within quota
    Brain-->>Core: Draft with citations
    Core-->>User: Evidence-checked result
```

## C. Offline calendar reminder

A previously synchronized event triggers a durable local reminder. The source age is visible. Notification delivery is recorded; remote calendar state is not mutated while disconnected.

```mermaid
sequenceDiagram
    participant Store
    participant Scheduler
    participant Core
    participant Desktop
    Store->>Scheduler: Due cached event
    Scheduler->>Core: Durable reminder task
    Core->>Core: Check deadline and duplicate key
    Core->>Desktop: Local notification
    Desktop-->>Core: Delivery acknowledgment
    Core->>Store: Record delivery state
```

## D. Autonomous coding task

The user authorizes a workspace and action scope. Mitra Code plans bounded edits in a worker, runs tests within resource and time caps, and reports the diff. Each external message, destructive action or expanded scope needs a separate gate decision.

```mermaid
sequenceDiagram
    actor User
    participant Core
    participant Gate
    participant Code
    participant Store
    User->>Core: Request code change
    Core->>Gate: Check workspace and command scope
    Gate-->>Core: Scoped approval
    Core->>Store: Persist task and attempt
    Core->>Code: Start bounded worker
    Code-->>Core: Diff and test evidence
    Core->>Store: Commit result
    Core-->>User: Report change and limitations
```

## E. Global emergency stop

The stop command uses a reserved control lane. Admission closes first; active scopes receive cancellation; unresponsive owned workers are terminated by deadline. Committed external effects remain and uncertain ones are reconciled.

```mermaid
sequenceDiagram
    actor User
    participant Core
    participant Worker
    participant Store
    User->>Core: Stop everything
    Core->>Store: Persist stop epoch
    Core->>Core: Close effectful admission
    Core->>Worker: Cancel all owned scopes
    Worker-->>Core: Stopped or unresponsive
    Core->>Worker: Force terminate if deadline exceeded
    Core->>Store: Reconcile tasks
    Core-->>User: Report stopped and unresolved
```

## F. Crash during external action

The pending action was committed before submission, but the response was lost. On restart the action remains blocked. Only a reliable remote receipt or proof of no effect permits resolution; no blind replay.

```mermaid
sequenceDiagram
    participant Core
    participant Store
    participant Connect
    Core->>Store: Commit pending effect key
    Core->>Connect: Submit action
    Note over Core,Connect: Core crashes before response
    Core->>Store: Recover uncertain action
    Core->>Connect: Query outcome by effect key
    Connect-->>Core: Receipt, no effect, or unknown
    Core->>Store: Resolve or hold RecoveryRequired
```

## G. Memory pressure on 4 GB device

Voice receives a short foreground lease; research pauses or is rejected according to resource estimates. Idle caches unload. If pressure remains, the system preserves stop and local controls and explains the delayed research task. All proposed thresholds remain unbenchmarked.

```mermaid
sequenceDiagram
    participant Voice
    participant Core
    participant Resources
    participant Research
    Voice->>Core: Foreground request
    Core->>Resources: Reserve bounded voice memory
    Resources->>Research: Pause or release optional worker
    Research-->>Resources: Resources released
    Resources-->>Core: Admit voice or degrade
    Core-->>Voice: Result or capacity explanation
```

## H. Connector authorization revoked

An authentication failure marks the connector unavailable, blocks queued mutations and informs the user. Reconnection requires fresh consent; an already submitted uncertain effect follows reconciliation rules.

```mermaid
sequenceDiagram
    participant Connect
    participant Core
    participant Store
    actor User
    Connect-->>Core: Token revoked
    Core->>Store: Suspend connector tasks
    Core-->>User: Reconnect required
    User->>Core: Reauthorize explicitly
    Core->>Connect: Validate new scope
    Connect-->>Core: Capability restored
    Core->>Store: Recheck eligible tasks and expiry
```

Future scenario tests should inject denial, timeout, cancellation, crash and resource pressure at each boundary. Scenario evidence does not imply these paths are implemented.
