# Update Architecture — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No auto-update functionality, update service, or signed artifact implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed application update architecture for the Mitra OS desktop application: update discovery, manifest verification, signed artifacts, version compatibility, download, integrity checks, installation, rollback, recovery, user notifications. Defines protections against update-channel compromise. Do not implement an update service.

## Update flow

| Step | Behavior |
|------|----------|
| Update discovery | Application checks for updates on user-configurable interval |
| Manifest verification | Update manifest downloaded and verified before any artifact download |
| Signed artifacts | Update artifacts signed; signature verified before installation |
| Version compatibility | Target version checked against current version and OS |
| Download | Artifact downloaded over secure channel |
| Integrity checks | Hash/signature of downloaded artifact verified |
| Installation | User prompted before install; install preserves user data |
| Rollback | Failed update rolls back to previous version |
| Recovery | Corrupted update recovered; previous version restored |
| User notifications | User notified of update availability, install result, rollback |

## Protections against update-channel compromise

- Update manifest and artifacts signed with a trusted key.
- Signature verified before any artifact is executed.
- Hash verified after download.
- Update channel uses secure transport (HTTPS).
- No automatic silent installation; user consent required.
- Rollback to previous version on failed update.

## User control

- User configures update check frequency.
- User may disable automatic downloads.
- User is notified before installation; may defer.
- User may roll back after a problematic update.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Installation and Packaging](INSTALLATION_PACKAGING.md)
- [Application Lifecycle](APPLICATION_LIFECYCLE.md)
- [Notification Center](NOTIFICATION_CENTER.md)
- [Settings](SETTINGS.md)
- [UI Security](UI_SECURITY.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
