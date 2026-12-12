# Onboarding — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, onboarding implementation, or permission granting is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed first-run onboarding for the Mitra OS desktop application: welcome, device capability assessment, privacy explanation, local/cloud processing choice, language selection, voice setup, optional model configuration, optional connector setup, permissions, completion. No permission silently granted. Supports skipping optional steps.

## Onboarding steps

| Step | Content | Optional? | Permission granted? |
|------|---------|-----------|---------------------|
| 1. Welcome | App introduction, disclaimers (not a medical professional) | No | No |
| 2. Device capability assessment | RAM, CPU, storage profile detection | No | No |
| 3. Privacy explanation | Local-first, data handling, health isolation | No | No |
| 4. Local/cloud processing choice | User chooses default routing | Yes | No |
| 5. Language selection | EN/HI/BN proposed | Yes | No |
| 6. Voice setup | Microphone permission request, wake-word opt-in | Yes | Only if user grants |
| 7. Optional model configuration | Local model download choice | Yes | No |
| 8. Optional connector setup | Connector authorization | Yes | Only if user authorizes |
| 9. Permissions | Review and set core permissions | Yes | Only if user grants |
| 10. Completion | Summary, finish | No | No |

## Permission boundaries

- No permission silently granted at any step.
- Each permission request shows purpose and consequences.
- Optional steps may be skipped without blocking onboarding.
- Skipping a permission-dependent feature disables that feature gracefully.

## Device capability assessment

- Detects RAM, CPU, storage; assigns performance profile (4 GB / 8 GB / 16 GB+).
- Profile is a recommendation; user may override.
- All performance estimates UNBENCHMARKED; no claim of reliable operation on any profile.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Voice Interface](VOICE_INTERFACE.md)
- [Model Management](MODEL_MANAGEMENT.md)
- [Connector Management](CONNECTOR_MANAGEMENT.md)
- [Performance Profiles](PERFORMANCE_PROFILES.md)
- [Account and Identity](ACCOUNT_IDENTITY.md)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
