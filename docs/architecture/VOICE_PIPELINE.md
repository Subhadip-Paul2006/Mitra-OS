# Mitra Voice pipeline

## Purpose and scope

This is a future offline-capable voice design for English, Hindi and Bengali. No microphone capture, wake-word engine or model is implemented. Voice input is untrusted, including recordings and replayed speech.

```mermaid
flowchart LR
    Mic[Microphone] --> Capture[Bounded capture]
    Capture --> Wake[Wake-word detector]
    Wake --> VAD[Voice activity detector]
    VAD --> STT[Offline speech to text]
    STT --> Intent[Intent parser]
    Intent --> Confirm{Consequential action?}
    Confirm -- Yes --> Consent[Human confirmation]
    Confirm -- No --> Core[Mitra Core]
    Consent --> Core
    Core --> TTS[Optional local speech output]
```

Capture and VAD own bounded buffers; wake-word processing stays local by default. The pipeline attaches source, confidence and language metadata to an intent event but never grants permission. A speaker profile is advisory and cannot replace authorization. Global cancellation must stop capture, inference and speech output promptly.

Candidates include CPAL, Rustpotter, Whisper.cpp, Sherpa-ONNX, Piper and Windows SAPI; all are unverified in the [technology matrix](TECHNOLOGY_VALIDATION_MATRIX.md). Before selection, compare language quality, model size, CPU latency, memory, licensing and Windows 10/11 compatibility on 4 GB hardware. Failure must degrade to text input without losing offline basic tasks. See [threat model](../security/THREAT_MODEL.md) and [resource budgets](../performance/RESOURCE_BUDGETS.md).
