# Voice Activity Detection and Endpointing

**Status: PROPOSED; documentation only; no VAD implemented.**
**Execution mode: documentation only.**

## Purpose

Define VAD and endpointing: speech start/end detection, silence thresholds, min/max utterance duration, pre-roll/post-roll, background noise handling, dynamic endpointing, and interaction modes.

## VAD candidates evaluated

| Candidate | Offline | Windows | Rust | CPU | RAM | License | Notes |
|-----------|---------|---------|------|-----|-----|---------|-------|
| Silero VAD | Yes | Yes | Bindings | Low | Low | MIT | Neural VAD, high accuracy |
| WebRTC VAD | Yes | Yes | Bindings | Very low | Very low | BSD | Energy-based, fast |
| Energy-based | Yes | Yes | Native Rust | Minimal | Minimal | MIT | Simple, higher false positives |
| sherpa-onnx VAD | Yes | Yes | Rust bindings | Low | Low | Apache | ONNX-compatible |

## VAD processing pipeline

```mermaid
flowchart LR
    Audio[Audio frames]
    Energy[Energy computation]
    Threshold{Above threshold?}
    Start[Speech start detected]
    Speech[Speech frames collected]
    Silence[Silence counter]
    End[Speech end detected]
    Out[Utterance emitted]

    Audio --> Energy
    Energy --> Threshold
    Threshold -- Yes --> Start
    Threshold -- No --> Silence
    Start --> Speech
    Speech --> Silence
    Silence -- Max silence reached --> End
    End --> Out
```

## Speech segmentation timeline

```mermaid
sequenceDiagram
    participant Audio as Audio stream
    participant VAD as VAD
    participant PreRoll as Pre-roll buffer
    participant PostRoll as Post-roll buffer
    participant STT as Speech recognition

    Audio->>VAD: frames
    VAD-->>PreRoll: buffer pre-roll
    VAD->>VAD: detect speech start
    VAD->>Speech: speech frames
    VAD-->>PostRoll: buffer post-roll
    VAD->>STT: complete utterance
```

## Endpointing decision tree

```mermaid
flowchart TD
    Start[Audio frame]
    Energy{Energy above threshold?}
    Noise{Background noise?}
    Start[Speech start]
    Duration{Min speech duration?}
    Silence{Max silence reached?}
    MaxDur{Max utterance reached?}
    End[Endpoint: emit utterance]
    Continue[Continue listening]

    Start --> Energy
    Energy -- No --> Noise
    Noise -- Yes --> Continue
    Noise -- No --> Continue
    Energy -- Yes --> Start
    Start --> Duration
    Duration -- No --> Continue
    Duration -- Yes --> Silence
    Silence -- No --> MaxDur
    MaxDur -- Yes --> End
    MaxDur -- No --> Continue
    Silence -- Yes --> End
```

## Voice activity state machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> PreRoll : audio frames buffered
    PreRoll --> SpeechStart : energy above threshold
    SpeechStart --> Speech : sustained speech
    Speech --> Speech : continued speech
    Speech --> PostRoll : silence detected
    PostRoll --> Idle : max silence reached
    PostRoll --> Speech : speech resumes
    Speech --> Idle : max utterance duration reached
```

## Interaction modes

| Mode | Min duration | Max duration | VAD sensitivity | Use case |
|------|-------------|--------------|-----------------|----------|
| Short commands | 300 ms | 5 s | High | "Open Notepad" |
| Long dictation | 500 ms | 60 s | Medium | "Summarize this document" |
| Continuous conversation | 300 ms | 30 s | Medium | Multi-turn dialogue |
| Emergency interruption | 200 ms | 3 s | Very high | "Mitra, stop" |
| Push-to-talk | N/A | N/A | N/A | Explicit mic activation |

## Latency impact

Endpointing delay directly affects time-to-first-spoken-response. Faster endpointing = lower latency but higher risk of cutting off mid-sentence. Dynamic endpointing adjusts silence thresholds based on background noise.

## Documentation-only boundary

No VAD model, no audio processing code, no endpointing logic implemented. All interfaces are illustrative Rust trait sketches inside Markdown only.