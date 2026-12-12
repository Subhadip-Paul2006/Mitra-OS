# Windows Security and Permissions

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows security implementation is introduced by this document.

## Purpose

Design Windows security and permission model for Mitra System on Windows. Cover user-level permissions, elevated operations, UAC boundaries, Windows ACL checks, integrity levels, application identity, credential isolation, session boundaries, sensitive API access, and permission revocation.

Evaluate Windows security architecture using official documentation. Do not design automatic UAC bypass. Do not treat administrator access as a default installation requirement. Create a permission decision matrix.

## User-level permissions

| Permission | Scope | Default | Approval |
|------------|-------|---------|----------|
| workspace:read | Read files in authorized workspace | Granted | Auto |
| workspace:write | Write files in authorized workspace | Denied | Interactive |
| workspace:destroy | Delete files in authorized workspace | Denied | Interactive + confirmation |
| command:allowlist | Run allowlisted commands | Denied | Interactive |
| ui:read | Read window metadata | Granted | Auto |
| ui:write | Modify window state | Denied | Interactive |
| ui:automation | Simulate input | Denied | Interactive + confirmation |
| hw:audio:read | Read audio device state | Granted | Auto |
| hw:audio:write | Change volume/mute device | Denied | Interactive |
| hw:display:read | Read display state | Granted | Auto |
| hw:display:write | Change display settings | Denied | Interactive |
| hw:power:read | Read battery/power state | Granted | Auto |
| hw:network:read | Read network state | Granted | Auto |
| sys:process:read | Read process list | Granted | Auto |
| sys:process:terminate | Terminate process | Denied | Interactive |
| sys:session:read | Read session state | Granted | Auto |
| sys:admin:op | Administrator operation | Denied | Interactive + UAC |

## Elevated operations

1. Administrator privileges not assumed; standard user is the default.
2. Elevated operations require explicit user approval via UAC prompt.
3. No automatic UAC bypass or elevation.
4. Mitra requests elevation only when the operation requires it.
5. Elevation decision logged with rationale.

## UAC boundaries

1. UAC is respected as a security boundary; never bypassed.
2. Operations requiring elevation are clearly marked to the user.
3. User can reject elevation; operation degrades gracefully.
4. Elevated operations run in separate integrity level.

## Windows ACL checks

1. File and object access checked via Windows ACL (GetNamedSecurityInfo).
2. Effective access computed before operation; not assumed from user identity.
3. Access denied reported with reason; no silent override.
4. ACL modifications require explicit user authorization.

## Integrity levels

1. Processes run at medium integrity by default.
2. High integrity (administrator) only for explicitly authorized operations.
3. Low integrity for untrusted operations where applicable.
4. UIPI prevents lower-integrity processes from modifying higher-integrity windows.

## Application identity

1. Mitra application identity verified via Windows Authenticode signature.
2. Unsigned or tampered binaries not trusted.
3. Application identity used for Windows Defender exclusion decisions (user-configured).

## Credential isolation

1. No credentials stored by default.
2. Credentials (if any) stored in Windows Credential Manager with user authorization.
3. No silent access to browser credentials or saved passwords.
4. Credential access audited.

## Session boundaries

1. User-session isolation respected; no cross-user access.
2. Session lock/unlock events published to System Event Router.
3. Operations paused on session lock; resume on unlock if authorized.
4. Fast user switching: per-user state isolated.

## Sensitive API access

| API | Sensitivity | Approval |
|-----|-------------|----------|
| Camera access | High | Interactive + explicit consent |
| Microphone access | High | Interactive + explicit consent |
| Clipboard access | Medium | Interactive |
| Process termination | Medium | Interactive |
| System settings change | High | Interactive + confirmation |
| Registry modification | High | Interactive + confirmation |
| Service installation | Prohibited | N/A |
| Driver installation | Prohibited | N/A |

## Permission revocation

1. User can revoke any permission at any time.
2. Revoked permissions stop active operations immediately.
3. Re-approval required for reinstatement.
4. Revocation decisions logged with timestamp.

## Permission decision matrix

| Operation | Required permissions | Approval level | Isolation | Audit |
|-----------|---------------------|----------------|-----------|-------|
| Read workspace file | workspace:read | Auto | Process | Yes |
| Write workspace file | workspace:write | Interactive | Process + checkpoint | Yes |
| Delete workspace file | workspace:destroy | Interactive + confirm | Process + checkpoint | Yes |
| Run allowlisted command | command:allowlist | Interactive | Job Object | Yes |
| Terminate process | sys:process:terminate | Interactive | Process | Yes |
| Change volume | hw:audio:write | Interactive | Process | Yes |
| Change brightness | hw:display:write | Interactive | Process | Yes |
| Access camera | Camera access | Interactive + consent | Process | Yes |
| Access microphone | Microphone access | Interactive + consent | Process | Yes |
| Modify system settings | sys:admin:op | Interactive + confirm | Elevated | Yes |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows security API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — security API FFI.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — action risk levels.
- [PROCESS_MANAGEMENT.md](PROCESS_MANAGEMENT.md) — process permissions.
- [FILE_SYSTEM_INTEGRATION.md](FILE_SYSTEM_INTEGRATION.md) — file permissions.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — sensitive data.
- [SECURITY_THREAT_MODEL.md](SECURITY_THREAT_MODEL.md) — threat-to-control mappings.
- [AGENTS.md](../../../../AGENTS.md) — permission gate invariants.

## Documentation-only boundary

No permission manager, ACL checker, or UAC integration exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.