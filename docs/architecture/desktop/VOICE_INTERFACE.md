# Voice Interface — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, microphone access, or voice implementation is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed voice interaction panel, integrated with Phase 05 voice architecture: wake-word status, push-to-talk, microphone selection, listening indicator, transcription preview, language selection, speech output controls, interruption, mute, privacy status. Supports English, Hindi, and Bengali as proposed languages. Does not imply microphone access without user permission.

## Core behaviors

- **Wake-word status**: shows whether wake-word detection is active; off by default; user-enabled.
- **Push-to-talk**: user holds or toggles a button to speak; clearly indicates when active.
- **Microphone selection**: user selects input device from available microphones; selection persisted.
- **Listening indicator**: visible indicator whenever the microphone is active; cannot be suppressed by the application.
- **Transcription preview**: live transcription shown as the user speaks; marked as provisional/low-confidence where applicable.
- **Language selection**: English, Hindi, Bengali supported as proposed languages; code-switching supported; language persisted per user.
- **Speech output controls**: voice output on/off, voice selection, rate; output indicates when the assistant is speaking.
- **Interruption**: user may interrupt assistant speech; interruption stops current output.
- **Mute**: global mute silences microphone and voice output; mute state visible in tray and panel.
- **Privacy status**: shows whether voice processing is local or cloud-routed; cloud routing requires explicit consent.

## Permission boundaries

- No microphone access without explicit user permission (see PRIVACY_PERMISSION_CENTER.md).
- Wake-word detection disabled until explicitly enabled.
- Voice data kept local by default; cloud speech-to-text/text-to-speech only with user consent.
- No voice recording stored without user consent; retention controls in Memory Explorer apply.

## Language support

| Language | Status | Notes |
|----------|--------|-------|
| English | Proposed | Primary language |
| Hindi | Proposed | Code-switching with English supported |
| Bengali | Proposed | Code-switching with English supported |

All language support is UNVERIFIED pending implementation and testing.

## Error states

- Microphone unavailable: "Microphone not available" with device-selection action.
- Permission denied: "Microphone permission denied" with permission-center action.
- Transcription low confidence: flagged with "Speak again" action.
- Speech output failure: "Voice output unavailable" with fallback to text.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Model Management](MODEL_MANAGEMENT.md)
- [Phase 05 Voice Architecture](../../voice/INDEX.md) — baseline (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
