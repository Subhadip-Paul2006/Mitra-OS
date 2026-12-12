# Health Data Vault — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design an isolated health data store (Personal Health Vault) for Mitra Health. Health data is kept local by default and is NOT stored in unrestricted general-purpose agent memory. All vault components, encryption, access control, and retention policies below are proposed architecture documentation.

## Vault design principles

1. **Isolation**: health data is stored in a separate, restricted domain isolated from general agent memory.
2. **Encryption at rest**: health data is encrypted at rest (Windows DPAPI candidate — UNVERIFIED).
3. **Encryption in transit**: any health data transmission requires explicit consent and uses encrypted channels.
4. **Per-user isolation**: each user's health data is isolated from other users' data.
5. **Consent-gated access**: vault access requires explicit user consent; caregiver access requires separate authorization.
6. **Data minimization**: only health data the user explicitly enters or imports is stored.
7. **Provenance labeling**: every stored item carries a provenance label and confidence indicator.
8. **Deletion and revocation**: user deletion and consent revocation requests are honored; revoked access is terminated immediately.

## Vault components

| # | Component | Responsibility |
|---|-----------|----------------|
| 1 | Personal Health Vault | Isolated health data store; encryption, access control, retention |
| 2 | Consent and Authorization Manager | User consent, caregiver authorization, revocation, access logging |
| 3 | Privacy and Redaction Gateway | Data minimization, redaction, consent-based transmission |
| 4 | Health Audit Manager | Audit logging of vault access, modifications, deletions |
| 5 | Data Export and Deletion Manager | Health data export, deletion, recovery, consent revocation |

## Encryption and key management (proposed)

| Aspect | Proposed approach | Status |
|--------|-------------------|--------|
| Encryption at rest | Windows DPAPI-encrypted local storage (candidate) | UNVERIFIED |
| Encryption in transit | TLS for any consented transmission | UNVERIFIED |
| Key management | Opaque key references; raw keys never in logs/config | UNVERIFIED |
| Key backup | Secure key backup and recovery (candidate) | UNVERIFIED |
| Per-user keys | Per-user isolation via separate encryption contexts | UNVERIFIED |

## Access control

| Access type | Requirement | Enforcement |
|-------------|-------------|-------------|
| User read own health data | Explicit consent | Vault access check |
| User write own health data | Explicit user confirmation | Vault write check |
| Caregiver read scoped data | Explicit user authorization + identity verification | Caregiver Permission Manager |
| Caregiver write | Not permitted (read-only scoped access) | Deterministic rule |
| Application/process access | No silent access; permission gate | Phase 02 permission gate |
| Cloud transmission | Explicit user consent; encrypted channel | Privacy and Redaction Gateway |

## Data lifecycle

| Stage | Behavior |
|-------|----------|
| Ingestion | User-entered or imported; authorized ingestion only; malware/document safety screening |
| Storage | Encrypted at rest in restricted health vault; per-user isolation |
| Access | Consent-gated; every access audited (redacted) |
| Modification | Explicit user confirmation required; audit log with actor and timestamp |
| Retention | Defined retention period; user-configurable where feasible |
| Export | User-initiated export; redacted audit trail included |
| Deletion | User deletion honored; deletion completeness verified; revoked access terminated |
| Recovery | Backup and restore (candidate); recovery point verified |

## Threat models

| Threat | Proposed control |
|--------|------------------|
| Lost device | Encryption at rest; per-user isolation; remote wipe consideration (UNVERIFIED) |
| Compromised account | Consent-gated access; MFA consideration for vault access (UNVERIFIED); session isolation |
| Backup exposure | Encrypted backups; key backup separate from data backup (UNVERIFIED) |
| Unauthorized access | Permission gate; consent verification; audit logging |
| Cross-user leakage | Per-user isolation; separate encryption contexts |
| Silent data sharing | Consent required for all sharing; no background transmission |
| AI-generated data confusion | Provenance labeling; unverified inferences marked |

## Integration with Phase 04

The Health Data Vault builds on Phase 04 Memory Architecture:
- Uses Phase 04 SQLite storage as the persistence engine candidate.
- Uses Phase 04 restricted medical memory domain for medical/credential data.
- Uses Phase 04 memory admission pipeline (8 stages) for health data ingestion.
- Uses Phase 04 backup/portability for export/restore.
- Uses Phase 04 resource profiles (Ultra Lite 4 GB / Balanced 8 GB / Performance 16 GB+).

Health data is NOT stored in unrestricted general-purpose agent memory. Medical data is never transmitted to free AI providers without explicit consent.

## Resource profiles

| Profile | Target RAM | Vault behavior |
|---------|-----------|----------------|
| Ultra Lite | 4 GB | Disk-based retrieval; on-demand decryption; bounded queues |
| Balanced | 8 GB | Moderate caching; selective in-memory decryption |
| Performance | 16 GB+ | Full feature set within bounds |

All resource budgets are UNBENCHMARKED.

## Documentation-only boundary

The Health Data Vault is proposed architecture documentation. No vault is implemented. No real health data is stored. No encryption is applied. Implementation requires explicit owner authorization and security review.

## Open decisions

- Encryption approach (DPAPI candidate) — UNVERIFIED; requires Windows security testing.
- Key backup and recovery approach — UNVERIFIED.
- Caregiver identity verification — UNVERIFIED.
- Remote wipe for lost devices — UNVERIFIED; requires security review.
