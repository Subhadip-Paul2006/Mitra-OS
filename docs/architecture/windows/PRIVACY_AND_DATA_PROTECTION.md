# Privacy and Data Protection

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or privacy implementation is introduced by this document.

## Purpose

Design privacy and data protection policies for Mitra System on Windows. Cover clipboard access, active window metadata, process lists, file paths, microphone state, camera state, network metadata, system logs, and hardware identifiers.

Define collection consent, data minimization, retention, encryption, access control, audit logging, and deletion. Do not automatically send sensitive system information to cloud models.

## Data categories

| Category | Sensitivity | Collection consent | Retention |
|----------|-------------|-------------------|-----------|
| Clipboard content | High | Explicit per-access | Session only |
| Active window metadata | Medium | Auto (title only) | 30 days |
| Process list | Low | Auto | 30 days |
| File paths | Medium | Auto (workspace only) | 30 days |
| Microphone state | High | Explicit per-session | Session only |
| Camera state | High | Explicit per-session | Session only |
| Network metadata | Low | Auto | 30 days |
| System logs | Medium | Auto | 90 days |
| Hardware identifiers | Medium | Auto | 30 days |

## Clipboard access

1. Clipboard read requires interactive approval per access.
2. Sensitive content (passwords, PII, health data) detected and flagged.
3. Clipboard content never sent to cloud models without explicit consent.
4. Clipboard access audited with content hash (not content itself).
5. User can clear clipboard history at any time.

## Active window metadata

1. Window titles may contain sensitive information; treated as medium sensitivity.
2. Window content never read without explicit consent.
3. Metadata (title, class, process) collected with auto consent.
4. User can exclude specific applications from window monitoring.

## Process lists

1. Process names and metadata collected with auto consent.
2. Process command lines may contain sensitive data; truncated or redacted.
3. Other users' processes not enumerated (session isolation).
4. Process list retained per retention policy.

## File paths

1. File paths within authorized workspace collected with auto consent.
2. Paths outside workspace not collected.
3. Paths treated as potentially sensitive; not sent to cloud models.
4. User can exclude specific folders from path tracking.

## Microphone and camera state

1. Microphone/camera state (on/off) collected only with explicit consent.
2. No audio or video recording without separate authorization.
3. Microphone/camera state changes published as system events (state only, no content).
4. Visual indicator when microphone/camera is active (where platform supports).

## Network metadata

1. Network connectivity status and adapter metadata collected with auto consent.
2. MAC addresses treated as hardware identifiers; hashed before storage.
3. No network traffic inspection or packet capture.
4. No remote host addresses logged without consent.

## System logs

1. System logs retained for debugging and audit.
2. Logs exclude credentials, PII, and sensitive data.
3. Log rotation with size and time limits.
4. User can export or delete logs at any time.

## Hardware identifiers

1. Hardware identifiers (MAC, disk serial, GPU ID) hashed before storage.
2. Hashed identifiers used for capability registry only.
3. Raw hardware identifiers never stored or transmitted.

## Collection consent

| Data type | Consent model | User can opt out |
|-----------|--------------|------------------|
| Read-only observation | Auto (implicit) | Yes |
| Sensitive state (mic/camera) | Explicit per-session | Yes |
| Clipboard access | Explicit per-access | Yes |
| System settings change | Explicit per-operation | Yes |

## Data minimization

1. Collect only data necessary for the requested operation.
2. Aggregate or truncate data where possible.
3. No collection of data "just in case" it might be useful.
4. Data minimization reviewed per component.

## Encryption

1. Sensitive data at rest encrypted via Windows DPAPI (user-configured).
2. Sensitive data in transit within the process not transmitted externally.
3. No network transmission of sensitive data without explicit consent.

## Access control

1. Data access restricted to components with appropriate permissions.
2. Cross-component data access audited.
3. User can view what data is stored about them.
4. User can delete their data at any time.

## Audit logging

1. All data access logged with: component, data type, timestamp, purpose.
2. Audit logs append-only; tamper-evident.
3. Audit retention per security policy.

## Deletion

1. User can delete all stored data at any time.
2. Deletion includes: clipboard history, window metadata, process lists, logs, capability cache.
3. Deletion confirmed with audit entry.
4. Data deleted from all storage locations.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — permission model.
- [CLIPBOARD](../../security/PERMISSION_MODEL.md) — clipboard operations.
- [AUDIO_HARDWARE.md](AUDIO_HARDWARE.md) — microphone privacy.
- [DISPLAY_AND_GRAPHICS.md](DISPLAY_AND_GRAPHICS.md) — window metadata.
- [SECURITY_THREAT_MODEL.md](SECURITY_THREAT_MODEL.md) — privacy threats.
- [AGENTS.md](../../../AGENTS.md) — sensitive data local invariant.

## Documentation-only boundary

No privacy manager, data protection, or consent system exists. All policies are proposed contracts inside Markdown only. All claims UNVERIFIED.