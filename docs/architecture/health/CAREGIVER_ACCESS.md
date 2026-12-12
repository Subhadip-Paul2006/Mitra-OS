# Caregiver Access — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design caregiver and sharing controls for Mitra Health. Caregiver access requires explicit user authorization, is scoped and time-limited, and is revocable. Caregiver access is not granted based solely on a claimed relationship.

## Caregiver access principles

1. **Explicit user authorization.** Caregiver access is granted only with explicit, recorded user authorization.
2. **Scoped access.** Caregiver access is limited to specific data categories and time periods.
3. **Expiration.** Caregiver authorizations expire after a defined period; renewal requires re-authorization.
4. **Revocation.** Users may revoke caregiver access at any time; revocation is immediate.
5. **Access logging.** All caregiver access is logged with actor, timestamp, and data accessed.
6. **Identity verification.** Caregiver identity is verified before access is granted; claimed relationship alone is insufficient.
7. **No assumed legal authority.** Legal authority (adult, dependent, legally authorized representative) is not assumed without verification.

## Caregiver access model

| # | Aspect | Description |
|---|--------|-------------|
| 1 | Authorization | Explicit user authorization required for each caregiver |
| 2 | Scope | Scoped to specific data categories (e.g., medication reminders, appointment reminders) |
| 3 | Expiration | Time-limited authorization; renewal requires re-authorization |
| 4 | Revocation | Immediate revocation on user request |
| 5 | Logging | All access logged (actor, timestamp, data, purpose) |
| 6 | Identity | Identity verification required before granting access |
| 7 | Legal authority | Adult/dependent/legally authorized representative distinction; not assumed without verification |
| 8 | Confirmation | Sharing confirmation presented to user before access granted |

## Caregiver access workflow (Mermaid)

```mermaid
flowchart TD
    U[User requests caregiver access] --> Auth[Explicit user authorization]
    Auth --> Verify[Caregiver identity verification]
    Verify -->|Verified| Scope[Define scoped access + expiration]
    Verify -->|Not verified| Deny[Deny access]
    Scope --> Confirm[User confirmation of scope]
    Confirm -->|Confirmed| Grant[Grant scoped, time-limited access]
    Confirm -->|Declined| Deny
    Grant --> Log[Log grant in audit]
    Access[Caregiver accesses data] --> Check[Check authorization valid + not expired]
    Check -->|Valid| Allow[Allow scoped access]
    Check -->|Expired/invalid| Block[Block access]
    Allow --> LogAccess[Log access in audit]
    Revoke[User revokes access] --> Terminate[Terminate access immediately]
    Terminate --> LogRevoke[Log revocation in audit]
```

## Data categories for caregiver sharing

| Category | Description | Shareable with caregiver |
|----------|-------------|--------------------------|
| Medication reminders | User-entered medication schedules | Yes (scoped) |
| Appointment reminders | User-entered appointments | Yes (scoped) |
| Symptom journal | User-reported symptom entries | Yes (scoped) |
| Health records | Imported medical records | Yes (scoped, with consent) |
| AI-generated summaries | Unverified inferences | No (not authoritative) |
| Audit records | Access and modification logs | No (user only) |

## Identity verification and legal authority

- Caregiver identity is verified before access is granted. The method of verification is UNVERIFIED and requires security review.
- The system distinguishes adults, dependents, and legally authorized representatives.
- Legal authority is not assumed without verification. A claimed relationship (e.g., "I am the user's spouse") is not sufficient for access.
- Caregiver access requires explicit user authorization regardless of claimed relationship.

## Revocation and expiration

- Users may revoke caregiver access at any time. Revocation is immediate and logged.
- Caregiver authorizations expire after a defined period. Renewal requires re-authorization (explicit user authorization + identity verification).
- Expired authorizations block access; the caregiver must re-request authorization.

## Documentation-only boundary

Caregiver access is proposed architecture documentation. No caregiver access system is implemented. No real users or caregivers are involved. No identity verification is performed. Implementation requires explicit owner authorization and security review.

## Open decisions

- Identity verification method — UNVERIFIED; requires security review.
- Authorization expiration duration — UNVERIFIED.
- Caregiver access scope granularity — UNVERIFIED.
- Legal authority verification process — UNVERIFIED; requires legal review.
