# Security Threat Model

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or security implementation is introduced by this document.

## Purpose

Evaluate security threats for Mitra System on Windows and create threat-to-control mappings. Generate an interactive Archify Windows security architecture.

Cover: privilege escalation, UAC bypass attempts, arbitrary process execution, unauthorized file modification, clipboard data leakage, microphone misuse, camera misuse, unauthorized system persistence, malicious process injection, DLL hijacking, path traversal, symlink/reparse-point attacks, credential theft, cross-user data exposure, unsafe shell commands, resource exhaustion, system event spoofing.

## Threat-to-control matrix

| Threat | Asset | Impact | Likelihood | Control | Control type |
|--------|-------|--------|------------|---------|-------------|
| Privilege escalation | System integrity | High | Low | UAC boundary respected; no bypass | Prevention |
| UAC bypass attempt | System integrity | High | Low | No elevation without user approval | Prevention |
| Arbitrary process execution | System integrity | High | Low | Command allowlist; argument validation | Prevention |
| Unauthorized file modification | User data | High | Medium | Workspace authorization; ACL checks | Prevention |
| Clipboard data leakage | User data | Medium | Medium | Explicit approval per access; content hashing | Prevention |
| Microphone misuse | Privacy | High | Low | Explicit consent; state-only monitoring | Prevention |
| Camera misuse | Privacy | High | Low | No camera activation by default | Prevention |
| Unauthorized system persistence | System integrity | High | Low | No service/driver installation; HKCU startup only | Prevention |
| Malicious process injection | System integrity | High | Low | Process boundary; no injection APIs | Prevention |
| DLL hijacking | System integrity | Medium | Low | Signed binaries; known DLL paths | Prevention |
| Path traversal | User data | High | Medium | Path canonicalization; workspace boundary | Prevention |
| Symlink/reparse-point attack | User data | High | Medium | Reparse point resolution; target verification | Prevention |
| Credential theft | Credentials | High | Low | No credential storage; Credential Manager only with consent | Prevention |
| Cross-user data exposure | Privacy | High | Low | Session isolation; ACL checks | Prevention |
| Unsafe shell commands | System integrity | High | Medium | Command allowlist; argument validation | Prevention |
| Resource exhaustion | Availability | Medium | High | Resource admission; budgets; throttling | Prevention |
| System event spoofing | Integrity | Medium | Low | Event authorization; source verification | Prevention |

## Security boundaries

1. **Permission Gateway** is the final authority; no model may bypass it.
2. **UAC boundary** is respected; never bypassed.
3. **Session isolation**: no cross-user data access.
4. **Workspace boundary**: file operations restricted to authorized workspace.
5. **Process boundary**: components run in isolated processes.
6. **Credential boundary**: no credentials stored by default.

## Attack surface

| Attack surface | Mitigation |
|---------------|-----------|
| Windows API surface | Documented stable APIs only; `windows` crate |
| COM/FFI surface | Documented `unsafe` contracts; minimal FFI |
| Event system | Event authorization; source verification |
| File system | ACL checks; path canonicalization |
| Clipboard | Per-access approval; content hashing |
| Audio/Video | Explicit consent; no default activation |
| Network | Read-only enumeration; no scanning |
| Startup | HKCU only; explicit user installation |

## Security invariants

1. No automatic privilege escalation.
2. Administrator privileges not assumed.
3. Read and write operations require separate permissions.
4. Hardware controls require capability detection.
5. Unsupported hardware features fail safely.
6. No silent camera or microphone activation.
7. Sensitive clipboard content protected.
8. User-session boundaries respected.
9. System modifications require appropriate approval.
10. Destructive actions require stronger confirmation.
11. Documented APIs preferred over undocumented.
12. Background execution respects Windows lifecycle.
13. Every privileged operation auditable.
14. Resource budgets enforced.
15. Cancellation and recovery designed.
16. Unsupported capabilities reported, not simulated.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — permission model.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — risk levels.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — data protection.
- [HARDWARE_CAPABILITIES.md](HARDWARE_CAPABILITIES.md) — capability as attack surface.
- [AGENTS.md](../../../../AGENTS.md) — security invariants.

## Documentation-only boundary

No threat model engine, security scanner, or access controller exists. All threat mappings are proposed inside Markdown only. All claims UNVERIFIED.