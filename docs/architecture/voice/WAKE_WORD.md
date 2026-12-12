# Wake-Word Detection Architecture

**Status: PROPOSED; documentation only; no wake-word engine implemented.**
**Execution mode: documentation only.**

## Purpose

Design a lightweight, continuously available wake-word subsystem for Mitra OS: default wake word "Mitra", support for "Hey Mitra", "Hello Mitra", custom/user-defined wake phrases, multiple wake phrases, temporary disabling, push-to-talk fallback, sensitivity controls, and pre-roll buffering.

## Wake-word detection pipeline

```mermaid
flowchart LR
    Mic[Microphone audio]
    Ring[Pre-roll ring buffer]
    WWD[Wake-word detector]
    Trigger[Wake-word triggered]
    VAD[Voice activity detection]

    Mic --> Ring
    Ring --> WWD
    WWD -->|wake word detected| Trigger
    WWD -->|no wake word| Ring
    Trigger --> VAD
    Ring -->|pre-roll audio| VAD
```

## Wake-word candidates evaluated

| Candidate | Windows support | Rust integration | Model required | Custom wake word | Offline | CPU | RAM | License | Notes |
|-----------|----------------|------------------|----------------|------------------|---------|-----|-----|---------|-------|
| Rustpotter | Yes | Native Rust | Yes (tflite) | Yes, with training | Yes | Low | Low | MIT | Porcupine alternative |
| openWakeWord | Yes | Via bindings | Yes | Yes, with training | Yes | Low | Low | MIT | On-device KWS |
| sherpa-onnx KWS | Yes | Rust bindings | Yes | Limited | Yes | Low | Low | Apache | ONNX Runtime |

Custom wake words cannot be generated without training or additional models — this is a documented limitation, not an assumption.

## Wake-word lifecycle state machine

```mermaid
stateDiagram-v2
    [*] --> Listening
    Listening --> Listening : no wake word
    Listening --> Detecting : potential match
    Detecting --> Listening : false match
    Detecting --> Active : wake word confirmed
    Active --> Listening : utterance complete / timeout
    Active --> Disabled : user disables wake word
    Disabled --> Listening : user re-enables wake word
    Disabled --> PushToTalk : push-to-talk fallback active
    PushToTalk --> Listening : push-to-talk released
```

## Sensitivity controls

Proposed sensitivity levels: Low, Medium, High. Higher sensitivity reduces false rejection but increases false acceptance. Configurable per user. Default: Medium.

## Pre-roll audio buffer

Short pre-roll buffer (proposed: ~500 ms) captures audio before wake-word confirmation so initial command words are not lost. Pre-roll is:
- Retained only in memory, never written to disk by default.
- Discarded if no wake word is detected within the window.
- Subject to privacy restrictions (see VOICE_SECURITY.md).

## False activation handling

```mermaid
flowchart TD
    Wake[Wake word detected]
    VAD{VAD confirms speech?}
    STT[Start speech recognition]
    Cancel[Cancel listening, return to idle]
    UserCorrection{User says stop listening}

    Wake --> VAD
    VAD -- Yes --> STT
    VAD -- No --> Cancel
    STTT[STT running]:::temp
    STT --> UserCorrection
    UserCorrection -- Yes --> Cancel
    UserCorrection -- No --> Continue[Continue processing]

    class STTT temp;
```

## Wake-word resource management

Continuous wake-word detection must remain within Ultra Lite (4 GB) budget. Proposed: lightweight model, low sample rate (16 kHz), periodic unloading when wake word is disabled.

## Documentation-only boundary

No wake-word model, no training data, no audio processing code. All interfaces are illustrative Rust trait sketches inside Markdown only.