# Speech Recognition Architecture

**Status: PROPOSED; documentation only; no speech recognition implemented.**
**Execution mode: documentation only.**

## Purpose

Define a provider-independent speech recognition gateway (STT): offline candidates (whisper.cpp, sherpa-onnx, Vosk), optional cloud candidates (Gemini audio, eligible free services), unified recognition contract, streaming, failover, and language support for English, Hindi, Bengali, and code-switching.

## Speech recognition gateway

```mermaid
flowchart TB
    Audio[Preprocessed audio frames]
    Router[Recognition router]
    Offline[Offline STT engine]
    Cloud[Cloud STT service]
    Contract[Unified recognition contract]
    Result[Transcript + metadata]

    Audio --> Router
    Router -->|offline mode| Offline
    Router -->|cloud mode / failover| Cloud
    Offline --> Contract
    Cloud --> Contract
    Contract --> Result
```

## Offline speech recognition candidates

| Candidate | Languages | Bengali | Hindi | English | Code-switch | Streaming | Offline | Model size | RAM | Windows | Rust | License |
|-----------|-----------|---------|-------|---------|-------------|-----------|---------|------------|-----|---------|------|---------|
| whisper.cpp | Multi | Partial | Partial | Good | Partial | Yes | Yes | ~1-3 GB | 1-4 GB | Yes | C/Rust | MIT |
| sherpa-onnx | Multi | Partial | Partial | Good | Partial | Yes | Yes | ~50-200 MB | 200-800 MB | Yes | Rust | Apache |
| Vosk | Multi | Partial | Partial | Good | Limited | Yes | Yes | ~50-500 MB | 100-500 MB | Yes | Rust | Apache |

Advertised multilingual support is not proof of accurate Bengali or mixed-language recognition — unverified until benchmarked.

## Optional cloud speech recognition candidates

| Candidate | Languages | Free tier | Windows | Rust | Privacy | Notes |
|-----------|-----------|-----------|---------|------|---------|-------|
| Gemini audio | Multi | Limited | Yes | Via API | Audio sent to cloud | Opt-in only |
| Eligible free services | Varies | Limited | Yes | Via API | Audio sent to cloud | Opt-in only |

Cloud recognition is never mandatory and requires explicit user authorization for audio transmission.

## Unified speech recognition contract

| Field | Type | Description |
|-------|------|-------------|
| transcript | string | Recognized text |
| language | string | Detected language code (en, hi, bn, code-switch) |
| segments | array | Segment timestamps (start, end, text) |
| partial | boolean | Partial (interim) vs final result |
| confidence | float? | Confidence where genuinely supported |
| engine | string | Recognition engine used |
| error | string? | Error status if recognition failed |
| cancellation_ref | string? | Reference for cancelling in-flight recognition |

## Offline recognition sequence

```mermaid
sequenceDiagram
    participant Audio as Audio pipeline
    participant Router as Recognition router
    participant Offline as Offline STT
    participant STT as Transcript result

    Audio->>Router: audio frames + language hint
    Router->>Offline: stream audio
    Offline-->>Router: partial results
    Offline->>Router: final transcript
    Router->>STT: transcript + metadata
```

## Cloud recognition sequence

```mermaid
sequenceDiagram
    participant Audio as Audio pipeline
    participant Router as Recognition router
    participant Cloud as Cloud STT service
    participant Consent as User consent
    participant STT as Transcript result

    Audio->>Router: audio frames
    Router->>Consent: request cloud authorization
    Consent-->>Router: authorized
    Router->>Cloud: stream audio
    Cloud-->>Router: transcript
    Router->>STT: transcript + metadata
```

## Recognition failover decision tree

```mermaid
flowchart TD
    Start[Recognition request]
    Mode{Offline or cloud?}
    OfflineOK{Offline engine available?}
    CloudOK{Cloud authorized?}
    Offline[Use offline STT]
    Cloud[Use cloud STT]
    Fail[Fallback: text input only]
    Degrade[Degrade gracefully]

    Start --> Mode
    Mode -- Offline --> OfflineOK
    Mode -- Cloud --> CloudOK
    OfflineOK -- Yes --> Offline
    OfflineOK -- No --> CloudOK
    CloudOK -- Yes --> Cloud
    CloudOK -- No --> Fail
    Cloud -->|failure| Degrade
    Offline -->|failure| Degrade
```

## Streaming transcription workflow

```mermaid
sequenceDiagram
    participant Mic as Microphone
    participant VAD as VAD
    participant STT as Speech recognition
    participant UI as User interface

    Mic->>VAD: audio frames
    VAD->>STT: stream frames
    STT-->>UI: partial transcript
    STT-->>UI: partial transcript
    STT->>UI: final transcript
```

## Documentation-only boundary

No speech recognition code, no model downloads, no inference, no cloud API credentials. All interfaces are illustrative Rust trait sketches inside Markdown only.