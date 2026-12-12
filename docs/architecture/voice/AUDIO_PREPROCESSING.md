# Audio Preprocessing Architecture

**Status: PROPOSED; documentation only; no audio preprocessing implemented.**
**Execution mode: documentation only.**

## Purpose

Define audio preprocessing stages: noise suppression, acoustic echo cancellation, automatic gain control, resampling, channel conversion, silence detection, normalization, and frame segmentation — as proposed contracts, not implemented code.

## Preprocessing pipeline

```mermaid
flowchart LR
    Raw[Raw PCM audio]
    Resample[Resampling]
    Channel[Channel conversion]
    NS[Noise suppression]
    AEC[Acoustic echo cancellation]
    AGC[Automatic gain control]
    Norm[Audio normalization]
    VAD[Silence / VAD gate]
    Frame[Frame segmentation]
    Out[Preprocessed frames]

    Raw --> Resample
    Resample --> Channel
    Channel --> NS
    NS --> AEC
    AEC --> AGC
    AGC --> Norm
    Norm --> VAD
    VAD --> Frame
    Frame --> Out
```

## Preprocessing technologies evaluated

| Technology | Function | CPU overhead | Memory overhead | Latency | Windows | Rust | License |
|------------|----------|--------------|-----------------|---------|---------|------|---------|
| RNNoise | Noise suppression | Low | Low | Low | Yes | Rust bindings | BSD |
| WebRTC AEC | Echo cancellation | Moderate | Moderate | Low | Yes | Rust bindings | BSD |
| WebRTC VAD | Voice activity | Low | Very low | Very low | Yes | Rust bindings | BSD |
| Rubato | Resampling | Low | Low | Low | Yes | Native Rust | MIT |
| Compatible Rust DSP | Normalization, gain | Low | Very low | Low | Yes | Native Rust | Various |
| Native C/C++ DSP | Echo, noise, AGC | Low-Moderate | Low | Low | Yes | FFI | Various |

## Processing profiles

| Profile | Noise suppression | Echo cancellation | AGC | Resample | Channel | Use case |
|---------|------------------|-------------------|-----|----------|---------|----------|
| Quiet room | Off | Off | On | As needed | Mono | Clean environment |
| Noisy environment | On | Off | On | As needed | Mono | Background noise |
| Headset | Off | Off | On | As needed | Mono | Near-field mic |
| Laptop mic | On | On | On | As needed | Mono | Built-in mic, fan noise |
| Speaker playback | Off | On | On | As needed | Mono | AEC critical, TTS playback |
| Low-resource | Minimal | Optional | On | As needed | Mono | 4 GB Ultra Lite |

Not every stage is necessary in every profile. Stages are enabled/disabled per profile and device context.

## Audio processing profile selection

```mermaid
flowchart TD
    Start[Audio stream starts]
    Env{Environment}
    Dev{Device type}
    Res{Resource profile}

    Start --> Env
    Env -- Quiet --> Q[Quiet room profile]
    Env -- Noisy --> N[Noisy environment profile]
    Env -- Playback --> P[Speaker playback profile]

    Dev -- Headset --> H[Headset profile]
    Dev -- Laptop --> L[Laptop mic profile]

    Res -- Ultra Lite --> U[Low-resource profile: minimal stages]
    Res -- Balanced --> B[Balanced profile: full stages]
    Res -- Performance --> F[Performance profile: all stages]

    Q --> Merge[Final preprocessing chain]
    N --> Merge
    P --> Merge
    H --> Merge
    L --> Merge
    U --> Merge
    B --> Merge
    F --> Merge
```

## Echo cancellation feedback architecture

```mermaid
flowchart LR
    TTS[TTS playback]
    Spk[Speaker output]
    Mic[Microphone input]
    Ref[Reference audio]
    AEC[AEC: reference + mic]
    Out[Clean mic audio]

    TTS --> Spk
    TTS --> Ref
    Spk -.->|acoustic path| Mic
    Mic --> AEC
    Ref --> AEC
    AEC --> Out
```

## Audio frame lifecycle

```mermaid
sequenceDiagram
    participant Device as Audio device
    participant Callback as Audio callback
    participant Ring as Ring buffer
    participant Preproc as Preprocessor
    participant VAD as VAD
    participant Wake as Wake-word detector

    Device->>Callback: PCM frames
    Callback->>Ring: write frames
    Ring->>Preproc: read frames
    Preproc->>VAD: speech detection
    Preproc->>Wake: wake-word scan
    VAD-->>Preproc: speech / silence
    Wake-->>Preproc: wake / no-wake
    Preproc->>Wake: buffered pre-roll (if wake)
```

## Documentation-only boundary

No audio processing code, no DSP libraries linked, no model loading. All interfaces are illustrative Rust trait sketches inside Markdown only.