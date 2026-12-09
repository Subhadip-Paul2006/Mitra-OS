# Permission model

## Decision boundary

```mermaid
flowchart TD
    Intent[Requested action] --> Classify[Classify capability and target]
    Classify --> Policy{Known policy and scope?}
    Policy -- No --> Deny[Deny with reason]
    Policy -- Yes --> Consent{Consequential action?}
    Consent -- Yes --> Owner[Owner confirmation]
    Owner --> Receipt[Scoped consent receipt]
    Consent -- No --> Receipt
    Receipt --> Gate{Independent gate recheck}
    Gate -- Pass --> Execute[Bounded execution]
    Gate -- Fail --> Deny
    Execute --> Audit[Redacted outcome record]
```

Read-only local metadata may be pre-authorized. File mutation, message send, network disclosure, process execution, Windows control and elevation need scoped user authorization. Health changes and paid actions are never autonomous. A deterministic gate checks actor, capability, target, expiry and receipt; the LLM cannot approve itself. Unknown policy denies.

The gate must check paths after Windows junction/reparse resolution, token scope and destination, and whether authorization still applies at execution time. Consent cannot be reused for a different target. Cancellation can stop eligible work. Acceptance requires denied-path, replay, expiry, alternate-tool and audit-redaction tests before implementation. See [threat model](THREAT_MODEL.md) and [data privacy](DATA_PRIVACY.md).
