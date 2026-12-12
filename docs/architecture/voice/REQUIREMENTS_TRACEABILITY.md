# Voice Requirements Traceability

**Status: PROPOSED; documentation only; no requirements verified.**
**Execution mode: documentation only.**

## Purpose

Stable voice requirement identifiers (MITRA-VOICE-*, MITRA-AUDIO-*, MITRA-WAKE-*, MITRA-VAD-*, MITRA-STT-*, MITRA-TTS-*, MITRA-LANG-*, MITRA-SPEAKER-*, MITRA-VCMD-*, MITRA-BARGE-*, MITRA-VOICESEC-*, MITRA-VOICEPERF-*) mapped to product requirements, architecture documents, responsible subsystems, visualizations, implementation milestones, verification tests, acceptance criteria, and verification status.

No future voice recognition or performance tests are marked as passed.

## Requirements matrix

| ID | Product requirement | Architecture doc | Responsible subsystem | Visualization | Milestone | Verification test | Acceptance criteria | Status |
|----|-------------------|------------------|----------------------|---------------|-----------|-------------------|---------------------|--------|
| MITRA-VOICE-001 | Voice subsystem provides audio capture, recognition, generation | VOICE_ARCHITECTURE.md | Voice Subsystem | voice-architecture | Phase 05 design | Design review | Architecture complete | PROPOSED |
| MITRA-AUDIO-001 | Windows audio capture via WASAPI/CPAL/Core Audio | AUDIO_CAPTURE.md | Voice Subsystem | audio-capture-pipeline | Phase 05 design | Design review | Capture specified | PROPOSED |
| MITRA-AUDIO-002 | Bounded audio ring buffer, no allocation in callback | AUDIO_CAPTURE.md | Voice Subsystem | audio-capture-pipeline | Phase 05 design | Design review | Buffer specified | PROPOSED |
| MITRA-AUDIO-003 | Device disconnection handled gracefully | AUDIO_CAPTURE.md | Voice Subsystem | device-lifecycle | Phase 05 design | Design review | Failure modes documented | PROPOSED |
| MITRA-WAKE-001 | Always-available wake-word detection while running | WAKE_WORD.md | Voice Subsystem | wake-word-pipeline | Phase 05 design | Design review | Pipeline specified | PROPOSED |
| MITRA-WAKE-002 | Custom wake words supported | WAKE_WORD.md | Voice Subsystem | wake-word-lifecycle | Phase 05 design | Design review | Custom wake word documented | PROPOSED |
| MITRA-WAKE-003 | Push-to-talk fallback available | WAKE_WORD.md | Voice Subsystem | wake-word-lifecycle | Phase 05 design | Design review | Fallback specified | PROPOSED |
| MITRA-VAD-001 | Voice activity detection with endpointing | VOICE_ACTIVITY_DETECTION.md | Voice Subsystem | vad-pipeline | Phase 05 design | Design review | VAD specified | PROPOSED |
| MITRA-VAD-002 | Multiple interaction modes supported | VOICE_ACTIVITY_DETECTION.md | Voice Subsystem | endpointing-tree | Phase 05 design | Design review | Modes documented | PROPOSED |
| MITRA-STT-001 | Offline speech recognition available | SPEECH_RECOGNITION.md | Voice Subsystem | stt-gateway | Phase 05 design | Design review | Offline STT specified | PROPOSED |
| MITRA-STT-002 | Cloud speech recognition opt-in only | SPEECH_RECOGNITION.md | Voice Subsystem | cloud-stt-sequence | Phase 05 design | Design review | Opt-in documented | PROPOSED |
| MITRA-STT-003 | Bengali, Hindi, English recognition supported | SPEECH_RECOGNITION.md | Voice Subsystem | stt-gateway | Phase 05 design | Design review | Languages documented | PROPOSED |
| MITRA-TTS-001 | Local speech generation available | SPEECH_GENERATION.md | Voice Subsystem | tts-gateway | Phase 05 design | Design review | Local TTS specified | PROPOSED |
| MITRA-TTS-002 | Cloud speech generation opt-in only | SPEECH_GENERATION.md | Voice Subsystem | cloud-tts-sequence | Phase 05 design | Design review | Opt-in documented | PROPOSED |
| MITRA-TTS-003 | Immediate interruption of speech | BARGE_IN_AND_CANCELLATION.md | Voice Subsystem | barge-in-sequence | Phase 05 design | Design review | Interruption specified | PROPOSED |
| MITRA-LANG-001 | Multilingual: English, Hindi, Bengali | MULTILINGUAL_INTERACTION.md | Voice Subsystem | lang-detection-tree | Phase 05 design | Design review | Languages documented | PROPOSED |
| MITRA-LANG-002 | Code-switching recognition | MULTILINGUAL_INTERACTION.md | Voice Subsystem | code-switching-flow | Phase 05 design | Design review | Code-switching documented | PROPOSED |
| MITRA-SPEAKER-001 | Speaker recognition is advisory, not authentication | SPEAKER_RECOGNITION.md | Voice Subsystem | speaker-verification | Phase 05 design | Design review | Boundaries defined | PROPOSED |
| MITRA-SPEAKER-002 | Speaker enrollment requires explicit consent | SPEAKER_RECOGNITION.md | Voice Subsystem | enrollment-sequence | Phase 05 design | Design review | Consent documented | PROPOSED |
| MITRA-VCMD-001 | Custom voice commands supported | CUSTOM_VOICE_COMMANDS.md | Voice Subsystem | command-matching | Phase 05 design | Design review | Commands specified | PROPOSED |
| MITRA-VCMD-002 | No arbitrary shell execution from voice | CUSTOM_VOICE_COMMANDS.md | Voice Subsystem | permission-execution | Phase 05 design | Design review | Safety rule documented | PROPOSED |
| MITRA-BARGE-001 | Emergency stop phrases supported | BARGE_IN_AND_CANCELLATION.md | Voice Subsystem | emergency-stop | Phase 05 design | Design review | Phrases documented | PROPOSED |
| MITRA-BARGE-002 | Emergency stop not cloud-dependent | BARGE_IN_AND_CANCELLATION.md | Voice Subsystem | emergency-stop | Phase 05 design | Design review | Local stop specified | PROPOSED |
| MITRA-VOICESEC-001 | Microphone consent required | VOICE_SECURITY.md | Voice Subsystem | privacy-decision | Phase 05 design | Design review | Consent documented | PROPOSED |
| MITRA-VOICESEC-002 | Raw audio not retained by default | VOICE_SECURITY.md | Voice Subsystem | deletion-sequence | Phase 05 design | Design review | Retention policy documented | PROPOSED |
| MITRA-VOICEPERF-001 | Ultra Lite (4 GB) voice profile | RESOURCE_MANAGEMENT.md | Voice Subsystem | resource-pressure | Phase 05 design | Design review | Profile documented | PROPOSED |
| MITRA-VOICEPERF-002 | Graceful degradation under pressure | RESOURCE_MANAGEMENT.md | Voice Subsystem | degradation-flow | Phase 05 design | Design review | Degradation specified | PROPOSED |

## Verification status

All requirements: PROPOSED — none verified by executable tests or benchmarks.

## Documentation-only boundary

No requirements database, no verification automation, no test suite implemented. All requirement IDs are documentation-only identifiers.