# Credential Management

**Status: PROPOSED; documentation only; no credential store implemented.**

## Purpose

The project owner intends to use multiple legitimate Gemini and NVIDIA API credentials. This document specifies a secure credential-management system for registering, storing, rotating, and accounting credentials without storing raw keys in markdown, config examples, logs, Graphify indexes, Archify artifacts, task payloads, or crash reports.

## Design

| Concern | Description |
|---|---|
| Credential registration | Register a credential with provider, account/project association, and scope. |
| Provider association | Link credential to one provider; a provider may have multiple credentials. |
| Account and project association | Record account and project for quota-scope attribution. |
| Credential scope | Define which models, tasks, and data classifications the credential may serve. |
| Secure storage | Evaluate Windows DPAPI for encrypted local storage; keys never in plaintext on disk. |
| Credential references | Runtime uses opaque references, never raw keys. |
| Credential health | Track success/failure, rate-limit events, and last-used timestamp. |
| Expiration | Record credential expiration where provider-supplied. |
| Revocation | Allow owner or system to disable a credential. |
| Rotation | Rotate credentials on schedule or compromise; rotation must not circumvent provider restrictions. |
| Usage accounting | Record requests and tokens per credential per reset window. |
| Credential disablement | Disable on failure, revocation, or owner request. |
| Failure handling | Fail closed; try next eligible credential; never expose raw key in errors. |

## Credential scope vs quota scope

Critically distinguish:

- API-key-level limits — per key.
- Account-level limits — per account.
- Project-level limits — per project.
- Organization-level limits — per organization.
- Model-level limits — per model.
- Provider-wide limits — per provider.

Multiple keys do not automatically multiply legitimate free quota. Multiple credentials are for legitimate separation, authorized projects, and supported failover only — not quota circumvention or quota evasion.

## Secure storage evaluation

Windows DPAPI is a candidate for encrypted local credential storage. DPAPI ties encryption to the Windows user/machine, suiting local-first storage. Backup, recovery, and cross-machine migration remain unmeasured.

## What must never contain raw API keys

- Markdown files.
- Configuration examples (use placeholders only).
- Logs.
- Graphify indexes.
- Archify artifacts.
- Task payloads.
- Crash reports.

## Credential lifecycle state machine

```mermaid
stateDiagram-v2
    [*] --> Registered
    Registered --> Healthy
    Healthy --> RateLimited : rate-limit response
    RateLimited --> Cooldown : bounded backoff
    Cooldown --> Healthy : cooldown elapsed
    Healthy --> Disabled : auth failed / revoked
    Healthy --> Expired : expiration reached
    Expired --> Registered : rotation
    Disabled --> [*]
    Expired --> [*]
    CredentialError --> [*]
    Healthy --> CredentialError : credential error
    Revoked --> [*]
    state RateLimited {
        [*] --> Waiting
        Waiting --> [*] : retry
    }
```

- Failed authentication moves a credential to disabled/credential-error.
- Rate-limit responses move to cooldown with bounded backoff.
- Revocation is immediate and requires owner re-registration.
- Expired credentials require rotation before reuse.

- Failed authentication moves a credential to disabled/credential-error.
- Rate-limit responses move to cooldown with bounded backoff.
- Revocation is immediate and requires owner re-registration.
- Expired credentials require rotation before reuse.

## Related

- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — quota accounting per credential.
- [PROVIDER_RESILIENCE.md](PROVIDER_RESILIENCE.md) — credential health feeds provider health.
- [AI_SECURITY.md](AI_SECURITY.md) — credential isolation and secret isolation.
- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — credential selection is gateway responsibility #8.
