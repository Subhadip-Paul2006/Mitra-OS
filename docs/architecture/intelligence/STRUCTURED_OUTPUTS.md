# Structured Outputs and Tool-Call Safety

**Status: PROPOSED; documentation only; no validator implemented.**

## Purpose

A provider-independent response contract supports plain text, structured JSON, classification, extracted data, tool requests, streaming responses, refusals, errors, and partial responses. All model-generated tool calls pass through an independent permission gateway; the model cannot authorize its own actions.

## Response types

- Plain text
- Structured JSON
- Classification
- Extracted data
- Tool request
- Streaming response
- Refusal
- Error
- Partial response

## Validation

| Check | Description |
|---|---|
| Schema validation | Validate against declared JSON schema. |
| Type validation | Check field types. |
| Required field validation | Ensure required fields present. |
| Output size limits | Bound response size. |
| Malformed response handling | Reject or bounded repair. |
| Bounded repair attempts | Limit repair attempts; then refuse. |
| Unsupported tool handling | Reject tools not in the allowlist. |
| Tool argument validation | Validate args against tool schema. |
| Response provenance | Record model, provider, version, timestamp. |
| Uncertainty representation | Express low confidence explicitly. |

## Structured response validation pipeline

```mermaid
flowchart TB
    Resp[Model response] --> Type{Response type?}
    Type -->|JSON| JS[Schema validation]
    Type -->|Classification| CL[Class validation]
    Type -->|Extraction| EX[Field validation]
    Type -->|Tool request| TC[Tool-call validation]
    Type -->|Text| TX[Text validation]
    JS --> Req[Required field check]
    CL --> Req
    EX --> Req
    TC --> Req
    TX --> Req
    Req --> Size{Output size within limit?}
    Size -- No --> Reject[Reject / refuse]
    Size -- Yes --> Repair{Malformed?}
    Repair -- Yes --> BoundedRepair[Bounded repair attempts]
    BoundedRepair -->|fail| Reject
    BoundedRepair -->|success| Validated[Validated response]
    Repair -- No --> Validated
    Validated --> Prov[Response provenance recorded]
```

## Model-generated tool request sequence

```mermaid
sequenceDiagram
    participant M as Model
    participant V as Tool validation
    participant G as Permission gate
    participant U as User
    participant X as Execution
    M->>V: propose tool call + args
    V->>V: validate schema & allowlist
    V-->>M: valid / invalid
    V->>G: permission decision
    G->>U: user confirmation (consequential)
    U-->>G: approve / deny
    G-->>X: authorized
    X->>X: bounded execution
    X-->>V: result verification
```

- The model cannot authorize its own actions.
- All model-generated tool calls pass through an independent permission gateway.

- Model proposes a tool call; it does not authorize it.
- Tool validation checks schema and allowlist independently.
- The permission gate makes the final decision.
- User confirmation for consequential actions.
- Execution is bounded and audited.
- Result verification confirms outcome.

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — structured output validation is gateway responsibility #13; tool-call validation #14.
- [AI_SECURITY.md](AI_SECURITY.md) — malicious model-generated tool requests.
- [PERMISSION_MODEL.md](../../security/PERMISSION_MODEL.md) — independent permission gate (Phase 02).
