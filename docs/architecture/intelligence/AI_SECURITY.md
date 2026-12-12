# AI Privacy and Security Architecture

**Status: PROPOSED; documentation only; no security controls implemented.**

## Purpose

Extend the existing threat model (Phase 02 [THREAT_MODEL.md](../../security/THREAT_MODEL.md) and [PERMISSION_MODEL.md](../../security/PERMISSION_MODEL.md)) to cover AI-specific threats.

## Threats and controls

| Threat | Control |
|---|---|
| API credential theft | DPAPI-encrypted local storage; opaque references; no raw keys in logs/config |
| Prompt injection | Separate source content from instructions; capability gate checks actions |
| Indirect prompt injection from documents/websites | Sanitize retrieved content; treat as untrusted |
| Malicious model-generated tool requests | Independent permission gate; model cannot self-authorize |
| Context leakage | User isolation; no cross-scope cache reuse |
| Sensitive information transmission | Data minimization; redaction; provider eligibility matrix |
| Cross-user cache leakage | Never reuse cached responses across users without authorization |
| Malicious provider responses | Response validation; treat model output as untrusted |
| Untrusted model downloads | Verify provenance; no automatic large-model downloads |
| Dependency compromise | License, security, maintenance review before adoption |
| Denial of service | Bounded queues, retries, cancellation, resource admission |
| Token exhaustion | Quota enforcement; fail closed |
| Unauthorized paid inference | No paid fallback; no automatic billing activation |
| Quota circumvention | No account/key rotation to evade limits |
| Model impersonation | Verify provider/model identity; pinned credentials |
| Provider configuration tampering | Signed config; integrity checks |

## Data classifications

Public, Internal, Personal, Sensitive, Medical, Credential, Restricted.

## Provider eligibility matrix (proposed)

| Data classification | Eligible providers | Notes |
|---|---|---|
| Public | Any verified free-tier provider | Standard routing |
| Internal | Approved free-tier providers | No sensitive data |
| Personal | Approved providers with consent | Consent required |
| Sensitive | Local or approved providers only | Redaction required |
| Medical | MedGemma-approved pathway only | Never unapproved free providers |
| Credential | Never transmitted to any provider | Local storage only |
| Restricted | Local only | No provider |

## Controls

- Data minimization — send only what is needed.
- Redaction — remove secrets and sensitive data before provider transmission.
- Secret isolation — credentials never in envelopes, traces, or indexes.
- Provider trust boundaries — each provider is an untrusted external boundary.
- Request authorization — consequential actions need gate approval.
- Response validation — validate all model outputs.
- Logging restrictions — no secrets or sensitive data in logs.
- Retention policies — bounded retention for context and cache.
- User consent — required for personal/sensitive data.
- Provider revocation — ability to revoke a provider or credential.

## AI security trust boundaries

```mermaid
flowchart TB
    subgraph Untrusted[Untrusted]
      Voice[Voice and replay]
      Web[Web and repository text]
      MCP[MCP server output]
      Provider[Model provider output]
    end
    subgraph Session["User session (trusted boundary)"]
      Core[Mitra Core]
      Gateway[Intelligence gateway]
      Gate{Permission gate}
      Store[(Local state)]
      Cred["Credential store (DPAPI)"]
    end
    Voice --> Core
    Web --> Gateway
    MCP --> Core
    Provider --> Gateway
    Core --> Gate
    Gateway --> Gate
    Gate --> OS[Windows action]
    Gate --> Network[External connector]
    Core --> Store
    Gateway --> Cred
```

## Sensitive-data routing decision tree

```mermaid
flowchart TD
    Data[Data classification] --> Med{Medical?}
    Med -- Yes --> MP[MedGemma-approved pathway only]
    Med -- No --> Cred{Credential?}
    Cred -- Yes --> NC[Never transmitted to provider]
    Cred -- No --> Restricted{Restricted?}
    Restricted -- Yes --> Local[Local only]
    Restricted -- No --> Sensitive{Sensitive/personal?}
    Sensitive -- Yes --> Approved[Approved providers + consent]
    Sensitive -- No --> Public[Any verified free-tier provider]
```

## Prompt injection containment

```mermaid
flowchart TD
    Input[Input from web/document/MCP] --> Sanitize[Sanitize; treat as untrusted]
    Sanitize --> Separate[Separate source content from instructions]
    Separate --> Gateway[Gateway processes instructions only]
    Gateway --> Validate[Response validation]
    Validate --> Output[Output to user]
```

Never transmit sensitive medical information to unapproved free providers.

## Related

- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — secure credential storage.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — no quota circumvention.
- [CONTEXT_MANAGEMENT.md](CONTEXT_MANAGEMENT.md) — sensitive-data filtering.
- [STRUCTURED_OUTPUTS.md](STRUCTURED_OUTPUTS.md) — response validation.
- [MEDICAL_INTELLIGENCE.md](MEDICAL_INTELLIGENCE.md) — medical data handling.
