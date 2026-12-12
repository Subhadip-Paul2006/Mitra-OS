# Unified Voice Architecture

**Status: PROPOSED; documentation only; no voice subsystem implemented.**
**Execution mode: documentation only.**

## Purpose

Define the complete Mitra Voice subsystem: audio capture, preprocessing, wake-word detection, VAD, speech recognition, language identification, speaker recognition, intent classification, custom command processing, conversation management, speech generation, audio playback, interruption detection, voice privacy, resource management, and voice observability — plus its boundaries with Mitra Core, Brain, Memory, Tasks, System, Connect, Health, Desktop, and CLI interfaces.

## Voice subsystem architecture

```mermaid
flowchart TB
    subgraph UI [Desktop and CLI interfaces]
        MicUI[Microphone UI]
        SpkUI[Speaker / headphone UI]
        MuteBtn[Mute / emergency stop]
    end

    subgraph VS [Voice Subsystem]
        capture[Audio capture]
        devices[Audio device management]
        preproc[Audio preprocessing]
        wake[Wake-word detection]
        vad[Voice activity detection]
        stt[Speech recognition]
        lang[Language identification]
        speaker[Speaker recognition]
        intent[Intent classification]
        cmds[Custom command processing]
        conv[Conversation management]
        tts[Speech generation]
        playback[Audio playback]
        interrupt[Interruption detection]
        privacy[Voice privacy]
        resources[Voice resource management]
        observability[Voice observability]
    end

    subgraph Core [Mitra Core]
        perm[Permission gateway]
        events[Event router]
        tasks[Task admission]
    end

    subgraph Brain [Mitra Brain]
        reasoning[Intent reasoning / LLM]
        context[Context assembly]
    end

    subgraph Memory [Mitra Memory]
        store[Memory store]
        prefs[Voice preferences]
    end

    subgraph Tasks [Mitra Tasks]
        reminders[Reminders and scheduling]
    end

    subgraph System [Mitra System]
        winops[Windows operations]
    end

    subgraph Connect [Mitra Connect]
        connectors[Calendar, notes, maps, apps]
    end

    subgraph Health [Mitra Health]
        medinfo[Restricted medical information]
    end

    UI -->|audio in / commands| VS
    VS -->|audio out / text| UI
    VS -->|intent event + metadata| Core
    Core -->|authorized action| Brain
    Brain -->|response| VS
    VS -->|preferences/context| Memory
    Memory -->|preferences| VS
    VS -->|task requests| Tasks
    VS -->|system commands| System
    VS -->|connector requests| Connect
    VS -.->|medical data restricted| Health
    Core -.->|permission gate| VS

    style VS fill:#e1f5fe,stroke:#01579b,stroke-width:2px
    style Core fill:#fff3e0,stroke:#e65100,stroke-width:2px
    style Brain fill:#f3e5f5,stroke:#4a148c,stroke-width:2px
    style Privacy fill:#ffebee,stroke:#b71c1c,stroke-width:2px
```

## Voice request lifecycle

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant Capture as Audio capture
    participant Wake as Wake-word detection
    participant VAD as Voice activity detection
    participant STT as Speech recognition
    participant Lang as Language identification
    participant Intent as Intent classification
    participant Perm as Permission gateway
    participant Brain as Mitra Brain
    participant Memory as Mitra Memory
    participant TTS as Speech generation
    participant Playback as Audio playback

    User->>Mic: speaks
    Mic->>Capture: PCM audio
    Capture->>Wake: continuous audio stream
    Wake-->>Capture: wake word detected
    Capture->>VAD: utterance audio
    VAD-->>Capture: speech segment boundaries
    Capture->>STT: audio frames
    STT->>Lang: detect language
    STT-->>Intent: transcript + language
    Intent-->>Perm: intent event + confidence
    Perm-->>Intent: authorized / denied
    alt authorized
        Intent->>Brain: reasoning request
        Brain->>Memory: preferences + context
        Memory-->>Brain: voice preferences
        Brain-->>Intent: response + action
        Intent->>TTS: synthesize response
        TTS->>Playback: audio stream
        Playback->>User: spoken output
    else denied
        Intent->>User: clarification or refusal
    end
```

## Subsystem dependency graph

```mermaid
graph TD
    Voice[Voice Subsystem]
    Core[Mitra Core]
    Brain[Mitra Brain]
    Memory[Mitra Memory]
    Tasks[Mitra Tasks]
    System[Mitra System]
    Connect[Mitra Connect]
    Health[Mitra Health]
    Desktop[Desktop / CLI]

    Voice -->|permission gateway| Core
    Voice -->|reasoning + intent| Brain
    Voice -->|preferences + context| Memory
    Voice -->|reminders + tasks| Tasks
    Voice -->|Windows operations| System
    Voice -->|connected apps| Connect
    Voice -.->|restricted medical| Health
    Voice -->|audio UI| Desktop

    style Voice fill:#e1f5fe,stroke:#01579b,stroke-width:3px
```

## Offline versus online processing

| Stage | Offline capable | Online optional | Notes |
|-------|----------------|-----------------|-------|
| Audio capture | Yes | No | Local Windows audio APIs |
| Wake-word detection | Yes | No | Lightweight local model |
| VAD | Yes | No | Energy / Silero / WebRTC VAD |
| Speech recognition (offline engine) | Yes | No | whisper.cpp / Vosk / sherpa-onnx local |
| Speech recognition (cloud) | No | Yes | Gemini audio, eligible free services |
| Language identification | Partial | Yes | Engine-dependent |
| Speaker recognition | Yes | No | Local embeddings, optional enrollment |
| Intent classification | Partial | Yes | Local rules or LLM fallback |
| Custom commands | Yes | No | Local pattern matching |
| Speech generation (local TTS) | Yes | No | Windows SAPI / Piper / sherpa-onnx TTS |
| Speech generation (cloud) | No | Yes | ElevenLabs, Gemini speech |
| Audio playback | Yes | No | Local Windows audio |

## Voice-to-runtime integration

```mermaid
flowchart LR
    subgraph Voice [Voice Subsystem]
        STT[Speech recognition]
        Intent[Intent classification]
        TTS[Speech generation]
    end

    subgraph Runtime [Mitra Runtime]
        Perm[Permission gateway]
        Events[Event router]
        Tasks[Task admission]
    end

    STT -->|transcript + metadata| Intent
    Intent -->|intent event| Perm
    Perm -->|authorized| Events
    Events -->|route to subsystem| Tasks
    Tasks -->|result| Voice
    Voice -->|TTS request| TTS
    TTS -->|audio| Voice

    style Perm fill:#fff3e0,stroke:#e65100,stroke-width:2px
```

## Voice invariants

1. **Local-first voice processing where feasible** — capture, wake-word, VAD, offline STT/TTS all run locally by default.
2. **No mandatory cloud speech recognition** — cloud STT/TTS is opt-in, never required for basic operation.
3. **No mandatory paid voice service** — all voice features must work on free-tier or local components.
4. **No permanently loaded large speech model on low-memory devices** without resource justification; lazy loading and unloading required.
5. **Wake-word detection must be resource-efficient** — continuous operation within Ultra Lite (4 GB) budget.
6. **Continuous microphone access requires explicit user consent** — no always-on mic without opt-in.
7. **Raw audio retention is disabled by default** — no audio recording without explicit consent.
8. **Voice recognition does not independently authorize privileged operations** — all consequential actions pass through the permission gateway.
9. **Speaker recognition is not equivalent to secure authentication** — advisory only, never sole authorization factor.
10. **Emergency stop must not depend exclusively on cloud inference** — local detection and cancellation required.
11. **Speech generation must support immediate interruption** — barge-in and cancellation at any point.
12. **Voice pipelines must support bounded execution** — timeouts, buffer limits, resource admission.
13. **Audio processing must respect Windows session boundaries** — per-session device access.
14. **Users must be able to disable microphone access** — global mute toggle.
15. **Language selection must be configurable** — English, Hindi, Bengali, code-switching.
16. **Offline deterministic commands must remain available where feasible** — local fallback path.
17. **Voice data must not be silently transmitted to external providers** — explicit authorization for cloud audio.
18. **Voice capabilities must degrade safely under resource pressure** — graceful degradation, never crash.

Each invariant maps to a future verification requirement (see OBSERVABILITY_AND_BENCHMARKS.md).

## Documentation-only boundary

All voice components are explicitly marked unimplemented. No Rust source, crate, Cargo, or runtime changes are made by these documents. No microphone access, no audio recording, no model downloads, no live inference.