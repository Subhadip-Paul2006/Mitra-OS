# Runtime security

**Status: PROPOSED.** The [permission model](../../security/PERMISSION_MODEL.md) owns product policy; this document maps it to future runtime boundaries. The model cannot authorize itself. [Interactive trust view](../visuals/phase-02/runtime-security.html).

| Action class | Proposed gate behavior |
|---|---|
| Read-only local | Scope and sensitivity check; bounded access |
| Local reversible mutation | Scoped authorization; record undo limits |
| Local destructive mutation | Explicit target confirmation and short expiry |
| External communication | Explicit recipient/content review when consequential |
| External account mutation | Scoped consent, receipt and idempotency policy |
| Administrative operation | Explicit UAC plus helper allowlist; deny by default |
| Sensitive health data | Separate purpose, user consent and local-first isolation |

```mermaid
flowchart LR
    Untrusted[Voice, web, model, MCP] --> Core[Mitra Core validation]
    Core --> Gate{Independent permission gate}
    Gate --> Worker[Scoped worker]
    Gate --> Helper[Optional elevated helper]
    Core --> Store[(Protected state)]
    Worker --> External[External service]
```

The boundaries are input→Core, model→policy, Core→worker, Core→helper, worker→external and Core→storage. Each transition validates origin, schema, capability, target, deadline and authorization receipt. The helper reauthorizes each command and never accepts arbitrary shell text.

```mermaid
flowchart TD
    Action[Proposed action] --> Typed{Known typed capability?}
    Typed -->|no| Deny[Deny]
    Typed -->|yes| Receipt{Current scoped receipt?}
    Receipt -->|no| Confirm[Ask owner or deny]
    Receipt -->|yes| Target{Target and effect within scope?}
    Target -->|no| Deny
    Target -->|yes| Admit[Resource and idempotency check]
```

```mermaid
sequenceDiagram
    participant User
    participant Core
    participant Gate
    participant Helper
    Core->>Gate: Admin action and exact target
    Gate->>User: Explain and request confirmation
    User-->>Gate: Scoped approval
    Gate->>Helper: Versioned allowlisted request
    Helper->>Helper: Verify client and scope again
    Helper-->>Core: Auditable result
```

```mermaid
flowchart LR
    Page[Untrusted page text] --> Model[Optional model interpretation]
    Model --> Proposal[Typed proposal]
    Proposal --> Validator[Schema and provenance validation]
    Validator --> Gate[Independent permission gate]
    Gate --> Effect[Authorized effect]
```

| Threat | Proposed control |
|---|---|
| Unauthorized IPC or forged event | Pipe DACL, token verification, typed origin and event IDs |
| Priority abuse/resource exhaustion | Fixed priority classes, per-origin caps, byte-bounded queues |
| Malicious payload or prompt injection | Typed capability boundary; content never becomes permission |
| Privilege escalation or subprocess misuse | Ordinary token default; helper allowlist; owned process/job |
| Sensitive event/log leak | Payload minimization, redaction, ACL, retention |
| Config tampering or untrusted registration | Protected layers, signed/validated descriptors, fail closed |
| Cancellation race or duplicate external action | Versioned transition, effect key and uncertainty hold |

```mermaid
flowchart TB
    IPC[Unauthorized IPC] --> Identity[Token and DACL]
    Injection[Prompt injection] --> Gate[Typed independent gate]
    Exhaustion[Resource abuse] --> Caps[Admission caps]
    Replay[Duplicate effect] --> Key[Effect key and reconciliation]
    Leak[Sensitive output] --> Redact[Redaction and ACL]
```

Future acceptance requires adversarial tests across all boundaries, including pipe squatting, low-integrity clients, reparse paths, forged receipts, malicious model output, duplicate external effects and unauthorized background work. See [IPC](IPC_PROTOCOL.md), [threat model](../../security/THREAT_MODEL.md) and [ADR-0027](../../decisions/ADR-0027.md).
