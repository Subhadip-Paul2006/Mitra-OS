# System Action Risk Levels and Policies

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or policy implementation is introduced by this document.

## Purpose

Define proposed system action risk categories for Mitra System on Windows. Map actions to required permissions, approval policy, execution isolation, audit requirements, and recovery options. Reconcile with Phase 08 approval policies. Do not create contradictory permission hierarchies.

## Risk categories

| Level | Name | Description | Examples |
|-------|------|-------------|----------|
| 0 | Read-only observation | Read-only; no system modification | Process list, file listing, battery status, network status |
| 1 | Reversible local action | Reversible; local only | Create temp file, adjust volume, change window focus |
| 2 | Persistent system modification | Persists after session | Create file, modify file, create registry key (user hive) |
| 3 | Destructive operation | Data loss possible | Delete file, terminate process, uninstall |
| 4 | Privileged operation | Requires elevation | Modify system settings, install software, change ACLs |
| 5 | Prohibited operation | Never permitted | Install driver, bypass UAC, access kernel, credential dumping |

## Action-to-policy mapping

| Action | Risk level | Required permissions | Approval | Isolation | Audit | Recovery |
|--------|-----------|---------------------|----------|-----------|-------|----------|
| Read file | 0 | workspace:read | Auto | Process | Yes | N/A |
| List directory | 0 | workspace:read | Auto | Process | Yes | N/A |
| Query battery | 0 | hw:power:read | Auto | Process | Yes | N/A |
| Query network | 0 | hw:network:read | Auto | Process | Yes | N/A |
| Enumerate windows | 0 | ui:read | Auto | Process | Yes | N/A |
| Create file | 1 | workspace:write | Interactive | Process | Yes | Checkpoint |
| Modify file | 1 | workspace:write | Interactive | Process | Yes | Checkpoint |
| Adjust volume | 1 | hw:audio:write | Interactive | Process | Yes | Reverse action |
| Change window focus | 1 | ui:write | Interactive | Process | Yes | Reverse action |
| Delete file | 3 | workspace:destroy | Interactive + confirm | Process + checkpoint | Yes | Recycle Bin |
| Terminate process | 3 | sys:process:terminate | Interactive | Process | Yes | Restart process |
| Install software | 4 | sys:admin:op | Interactive + confirm | Elevated | Yes | Uninstall |
| Modify system settings | 4 | sys:admin:op | Interactive + confirm | Elevated | Yes | Restore settings |
| Change ACLs | 4 | sys:admin:op | Interactive + confirm | Elevated | Yes | Restore ACLs |
| Install driver | 5 | — | Prohibited | N/A | Yes | N/A |
| Bypass UAC | 5 | — | Prohibited | N/A | Yes | N/A |
| Credential dumping | 5 | — | Prohibited | N/A | Yes | N/A |

## Approval policy

| Approval level | Description | Examples |
|---------------|-------------|----------|
| Auto | No user interaction required | Read-only operations |
| Interactive | User prompted before execution | File writes, volume changes |
| Interactive + confirmation | User must explicitly confirm (typed confirmation) | File deletion, system settings |
| Prohibited | Operation never permitted | Driver installation, UAC bypass |

## Execution isolation

| Isolation level | Description |
|----------------|-------------|
| Process | Operation runs in isolated process |
| Process + checkpoint | Checkpoint before operation; rollback on failure |
| Job Object | Process bounded by Windows Job Object limits |
| Elevated | Operation runs with administrator privileges (rare) |
| None | Prohibited operations have no isolation |

## Audit requirements

All operations at Level 1+ are audited with:

- Action type and target
- User identity and session
- Timestamp
- Approval decision and rationale
- Result (success/failure)
- Error details if failed

Audit records are append-only; retention per user-configured policy.

## Recovery options

| Recovery | Description |
|----------|-------------|
| N/A | No recovery needed (read-only) |
| Reverse action | Undo the operation (volume change, focus change) |
| Checkpoint | Rollback to pre-operation checkpoint |
| Recycle Bin | Restore deleted file from Recycle Bin |
| Restart process | Restart terminated process |
| Uninstall | Remove installed software |
| Restore settings | Restore modified system settings |
| Restore ACLs | Restore modified ACLs |

## Reconciliation with Phase 08

Phase 08 approval policies (Levels 0–4, standing authorization, audit) are reused without contradiction:

- Phase 08 Level 0 (auto-approved) maps to Risk Level 0 (read-only).
- Phase 08 Level 1 (interactive) maps to Risk Levels 1–2.
- Phase 08 Level 2 (standing authorization) maps to pre-approved operation lists.
- Phase 08 Level 3 (explicit consent) maps to Risk Level 3 (destructive).
- Phase 08 Level 4 (emergency override) maps to Risk Levels 4–5 with additional controls.

No contradictory permission hierarchies are created.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [PROCESS_MANAGEMENT.md](PROCESS_MANAGEMENT.md) — process risk levels.
- [FILE_SYSTEM_INTEGRATION.md](FILE_SYSTEM_INTEGRATION.md) — file risk levels.
- [WINDOW_MANAGEMENT.md](WINDOW_MANAGEMENT.md) — window risk levels.
- [AUDIO_HARDWARE.md](AUDIO_HARDWARE.md) — audio risk levels.
- [DISPLAY_AND_GRAPHICS.md](DISPLAY_AND_GRAPHICS.md) — display risk levels.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource risk levels.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — sensitive data actions.
- [SECURITY_THREAT_MODEL.md](SECURITY_THREAT_MODEL.md) — threat-to-control mappings.

## Documentation-only boundary

No action risk classifier, approval engine, or audit logger exists. All policies are proposed contracts inside Markdown only. All claims UNVERIFIED.