# Voice Resource Management

**Status: PROPOSED; documentation only; no resource management implemented.**
**Execution mode: documentation only.**

## Purpose

Define voice processing profiles for Ultra Lite (4 GB), Balanced (8 GB), and Performance (16 GB+): memory budgets, model loading/unloading, CPU utilization, concurrent task limits, and degradation behavior under resource pressure.

## Voice resource profiles

| Component | Ultra Lite (4 GB) | Balanced (8 GB) | Performance (16 GB+) |
|-----------|-------------------|-----------------|----------------------|
| Wake-word model | Always loaded, lightweight | Always loaded | Always loaded |
| VAD model | Lightweight (WebRTC) | Silero VAD | Silero VAD |
| STT model | Unloaded when idle | Loaded on demand | Loaded on demand |
| TTS model | Windows SAPI (OS-provided) | Piper / sherpa-onnx | Piper / sherpa-onnx + cloud |
| Speaker recognition | Disabled | Optional enrollment | Optional enrollment |
| Concurrent speech tasks | 1 | 2 | 4 |
| Audio buffers | Bounded, small | Bounded, medium | Bounded, large |
| Model loading latency | Minimized | Standard | Standard |
| Native runtime overhead | Minimized | Standard | Standard |

## Model activation and unloading

```mermaid
stateDiagram-v2
    [*] --> Unloaded
    Unloaded --> Loading : resource admission granted
    Loading --> Loaded : model loaded
    Loaded --> Idle : not in use
    Idle --> Unloading : idle timeout / pressure
    Unloading --> Unloaded : model unloaded
    Loading --> Unloaded : admission denied
    Loaded --> Unloading : resource pressure
```

## Resource pressure state machine

```mermaid
stateDiagram-v2
    [*] --> Normal
    Normal --> LowRAM : available RAM < threshold
    Normal --> HighCPU : CPU > threshold
    Normal --> Thermal : thermal pressure
    Normal --> Battery : battery-saver mode
    Normal --> Gaming : gaming mode detected
    LowRAM --> Degraded : unload idle models
    HighCPU --> Degraded : reduce concurrent tasks
    Thermal --> Degraded : throttle processing
    Battery --> Degraded : prefer offline/local
    Gaming --> Degraded : minimize background
    Degraded --> Normal : pressure relieved
    Degraded --> Minimal : severe pressure
    Minimal --> Normal : pressure relieved
```

## Operating profile comparison

```mermaid
flowchart TD
    UltraLite[Ultra Lite: 4 GB]
    Balanced[Balanced: 8 GB]
    Performance[Performance: 16 GB+]

    UltraLite -->|lightweight wake-word| WW[Wake-word: always on]
    UltraLite -->|models unloaded when idle| STT[STT: on-demand]
    UltraLite -->|Windows SAPI| TTS[TTS: SAPI]
    UltraLite -->|1 concurrent task| CT[Tasks: 1]

    Balanced -->|full wake-word| WW
    Balanced -->|loaded on demand| STT
    Balanced -->|Piper / sherpa-onnx| TTS
    Balanced -->|2 concurrent tasks| CT

    Performance -->|full wake-word| WW
    Performance -->|loaded on demand| STT
    Performance -->|Piper + cloud| TTS
    Performance -->|4 concurrent tasks| CT
```

## Voice processing degradation flow

```mermaid
flowchart TD
    Start[Voice request]
    RAM{Available RAM?}
    CPU{CPU usage?}
    Thermal{Thermal pressure?}
    Degrade[Degrade gracefully]
    Minimal[Minimal voice: wake-word only]
    Unavailable[Voice unavailable: text fallback]

    Start --> RAM
    RAM -- Low --> Degrade
    RAM -- OK --> CPU
    CPU -- High --> Degrade
    CPU -- OK --> Thermal
    Thermal -- Yes --> Degrade
    Thermal -- No --> Full[Full voice]
    Degrade --> Minimal
    Minimal --> Unavailable
```

## Behavior under resource pressure

| Condition | Proposed behavior |
|-----------|------------------|
| Low available RAM | Unload idle models, prefer lightweight wake-word, reduce buffers |
| High CPU usage | Reduce concurrent speech tasks, defer non-urgent processing |
| Gaming | Minimize background audio processing, prefer push-to-talk |
| Battery-saving mode | Prefer local/offline, reduce model loading frequency |
| Thermal pressure | Throttle processing, delay model loading |
| Concurrent research/coding tasks | Voice defers to primary task, reduced priority |

## Resource admission

Before model activation, resource admission checks available RAM and CPU. If admission is denied, the model remains unloaded and the voice feature degrades gracefully.

## Documentation-only boundary

All resource budgets are UNBENCHMARKED. No resource manager, no model loader, no admission controller implemented. All interfaces are illustrative Rust trait sketches inside Markdown only.