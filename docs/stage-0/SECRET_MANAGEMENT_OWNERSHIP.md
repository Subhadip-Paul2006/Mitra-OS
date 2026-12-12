# Credential and Secret Ownership Reconciliation — Loop E

**Status: Stage 0 finding — proposed ownership assignment, documentation only.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, credential store, or runtime behavior is changed by this document. No real secrets are referenced, stored, or printed in this document.

## Purpose

Assign one canonical secret-management authority, close the gap that credentials are mentioned across Phase 06 (connectors), Phase 08 (automation), and security docs without a single owner, and document the storage and handling contract Stage 1 must implement.

## Source specifications reviewed

| Document | Phase | Subsystem | Relevant content |
|---|---|---|---|
| docs/security/SECRET_MANAGEMENT.md | — | Security | No secrets in source, examples, logs or Graphify; DPAPI or equivalent OS-backed storage under user identity; rotate, revoke, minimize scopes; never send secrets to model context; CI secret-pattern checks |
| docs/security/PERMISSION_MODEL.md | — | Security | Connector credentials validated at task validation; consent receipt binds actor, capability, target, expiry |
| docs/architecture/automation/AUTOMATION_ARCHITECTURE.md | 08 | Mitra Automate | Mitra Connect owns trigger admission from connector events and credential management (Phase 06) |
| docs/architecture/automation/TASK_LIFECYCLE.md | 08 | Mitra Automate | Task validation checks connector credentials before admission |
| ADR-0069 / ADR-0074 / ADR-0075 | 06–07 | Connect / Research | Connectors isolated; scoped permissions; OAuth scopes minimized; tool allowlist enforced by permission gateway |

## Contradiction: no canonical secret owner

SECRET_MANAGEMENT.md states the storage policy (DPAPI or equivalent OS-backed storage under user identity) but names no owning component. AUTOMATION_ARCHITECTURE.md assigns "credential management" to Mitra Connect (Phase 06). TASK_LIFECYCLE.md validates connector credentials at admission but assigns no credential store. No document says who holds the DPAPI key material, who rotates or revokes, or what happens to secrets on uninstall.

## Reconciliation decision

**One canonical authority: a Secret Vault owned by Mitra Core**, backed by DPAPI (or equivalent OS-backed storage) under the user identity. Mitra Connect owns connector credentials and OAuth lifecycle *as consumers through the Core vault* — Connect requests, stores, and retrieves scoped credentials; it does not maintain a second store.

### Responsibilities of the owner (Mitra Core — Secret Vault)

| Responsibility | Contract |
|---|---|
| Storage authority | Single encrypted store under the user identity via DPAPI or equivalent OS-backed storage; compatibility-tested on Windows 10/11 x64 before use |
| Scope | Connector credentials, OAuth tokens, consent-receipt sealing keys if used; nothing else |
| Rotation and revocation | Explicit rotate and revoke operations; minimized scopes at issuance |
| Model isolation | Secrets never sent to model context; models handle only capability-level references, never secret material |
| Source/log/Graphify hygiene | No secrets in source, examples, logs, or Graphify output (SECRET_MANAGEMENT.md) |
| CI hygiene | Secret-pattern checks in CI as a signal only; cannot prove absence of every secret |
| Uninstall | User-controlled data-retention choice for stored credentials (Phase 12 BACKUP_RESTORE_UNINSTALL.md) |

### What consumers own (not the vault)

| Consumer | Owns |
|---|---|
| Mitra Connect | Connector adapter credentials and OAuth lifecycle; requests scoped credentials from the vault; least-privilege scopes; connector failures contained |
| Mitra Core task validation | Checks connector credential presence/validity as a validation input before admitting a task |
| Permission Gateway | Authorizes use of a credential for a consequential action; never holds the secret itself |

## Unresolved after reconciliation (open decisions, Stage 1)

- DPAPI vs equivalent: confirm DPAPI availability and behavior under the target user profile on Windows 10/11 (roaming profiles, VM scenarios) — compatibility testing required.
- Key material lifecycle: machine-bound vs user-bound DPAPI; backup/recovery story for the vault.
- Whether consent receipts are sealed with vault keys or a separate key hierarchy.
- Audit events for secret access: what is logged (access yes/no) without logging secret material.
- Rotation schedule and revocation propagation to running connectors.

## Verification status

UNVERIFIED — documentation only. No vault code exists; DPAPI compatibility on target hardware is untested. No secrets exist in the repository to rotate or revoke.

## Cross-references

- docs/security/SECRET_MANAGEMENT.md — storage policy (single source of truth for handling rules)
- docs/security/PERMISSION_MODEL.md — consent receipt and gate recheck
- docs/architecture/automation/AUTOMATION_ARCHITECTURE.md — Connect credential management (Phase 06)
- docs/architecture/automation/TASK_LIFECYCLE.md — credential validation at task admission
- docs/architecture/desktop/BACKUP_RESTORE_UNINSTALL.md — user data-retention choice at uninstall
