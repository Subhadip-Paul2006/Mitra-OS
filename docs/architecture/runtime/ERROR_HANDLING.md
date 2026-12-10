# Error handling

**Status: PROPOSED.** Every error has a stable category, safe user message, correlation ID, redacted diagnostic and recovery instruction. Attempt retry policy is finite and must inspect whether an effect could have committed.

| Category | Severity and retry | User message and recovery |
|---|---|---|
| Validation | Warning; no retry unchanged | Correct input; log schema reason |
| Authorization | Warning; no automatic retry | Request or renew scoped approval |
| Configuration | Error; no effectful admission | Repair config or restore last good |
| Resource exhaustion | Warning; bounded defer | Free resources or change profile |
| Timeout/cancellation | Info or warning; no blind retry | Show stopped/uncertain state |
| Network/dependency | Warning; bounded backoff if safe | Report degraded capability |
| Persistence | Critical; close effects | Preserve state and repair |
| Platform | Error; validate Windows/session capability | Show unsupported operation |
| Internal invariant | Critical; isolate and stop admission | Capture redacted diagnostic |
| External outcome unknown | Critical for that effect; no retry | Reconcile or seek owner action |

```mermaid
flowchart TD
    Err[Error] --> Unknown{Effect outcome unknown?}
    Unknown -->|yes| Hold[RecoveryRequired]
    Unknown -->|no| Policy{Safe and retryable?}
    Policy -->|yes| Bounded[Finite backoff]
    Policy -->|no| Terminal[Fail or degrade]
```

```mermaid
flowchart LR
    Worker[Worker error] --> Supervisor[Classify and redact]
    Supervisor --> Task[Task transition]
    Supervisor --> Health[Capability health]
    Health --> Essential{Essential loop?}
    Essential -->|yes| Stop[Close admission]
    Essential -->|no| Degrade[Isolate capability]
```

Error codes must not reveal tokens, medical records or raw personal data. Crash loops have a finite restart budget. Future acceptance requires category mapping, user wording, retry bounds, supervisor escalation and unknown-outcome tests. See [observability](OBSERVABILITY.md), [lifecycle](TASK_LIFECYCLE.md) and [recovery](PERSISTENCE_AND_RECOVERY.md).
