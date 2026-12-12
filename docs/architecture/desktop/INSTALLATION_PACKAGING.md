# Installation and Packaging — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No installer generated, Windows registry modified, system permission changed, or packaging tooling installed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Research and document installation and packaging options for the Mitra OS desktop application: MSIX, MSI, WiX Toolset, Windows App Installer, per-user installation, per-machine installation, portable distribution. Evaluate administrator requirements, signing, distribution, upgrade behavior, rollback, dependencies, installation footprint, uninstallation, enterprise compatibility. Do not build an installer in this phase.

## Packaging options

| Option | Admin required | Per-user | Per-machine | Portable | Signing | Rollback | Notes |
|--------|----------------|----------|-------------|----------|---------|----------|-------|
| MSIX | No (per-user) / Yes (per-machine) | Yes | Yes | No | Recommended | Built-in | Modern Windows format |
| MSI | Yes | No | Yes | No | Recommended | Limited | Traditional installer |
| WiX Toolset | Yes (build) | Yes | Yes | No | Recommended | Custom | Builds MSI/MSIX |
| Windows App Installer | No (per-user) | Yes | No | No | Required | Limited | Sideloading via .msix |
| Portable (ZIP) | No | Yes | No | Yes | Optional | Manual | No installation; xcopy deploy |

## Evaluation criteria

- **Administrator requirements**: ordinary features must not require administrator privileges for installation or operation.
- **Signing**: installer signed to prevent tampering; unsigned installers rejected.
- **Distribution**: how users obtain the installer (direct download, store, enterprise).
- **Upgrade behavior**: in-place upgrade preserves user data.
- **Rollback**: ability to roll back a failed upgrade.
- **Dependencies**: WebView2, runtime dependencies; minimized for end users.
- **Installation footprint**: disk space required; suitable for 4 GB target.
- **Uninstallation**: clean removal with data-retention choices.
- **Enterprise compatibility**: silent install, group policy, deployment tools.

## Preferred candidate (PROPOSED, unverified)

**MSIX via Windows App Installer** is proposed for per-user installation, with **portable ZIP** as an alternative for users who cannot install. Rationale: no administrator required for per-user MSIX, built-in rollback, modern Windows format, clean uninstall. This is UNVERIFIED pending:
- MSIX signing and distribution validation
- WebView2 dependency footprint on 4 GB systems
- Enterprise deployment testing

No installer is built in this phase.

## Uninstallation data-retention choices

On uninstall, user is offered:
- Keep user data (settings, memory, tasks) — default
- Delete user data — explicit choice
- Keep health data separately — health data isolated (Phase 11)

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Update Architecture](UPDATE_ARCHITECTURE.md)
- [Backup, Restore and Uninstall](BACKUP_RESTORE_UNINSTALL.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [UI Security](UI_SECURITY.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
