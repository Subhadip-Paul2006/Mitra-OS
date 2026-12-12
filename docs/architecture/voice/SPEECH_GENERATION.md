# Speech Generation Architecture

**Status: PROPOSED; documentation only; no speech generation implemented.**
**Execution mode: documentation only.**

## Purpose

Define a provider-independent speech generation gateway (TTS): local candidates (Windows SAPI, Piper, sherpa-onnx TTS), optional cloud candidates (ElevenLabs, Gemini speech), voice selection, streaming, buffering, playback cancellation, and language-aware voice routing.

## Speech generation gateway

```mermaid
flowchart TB
    Text[Response text]
    Router[TTS router]
    Local[Local TTS engine]
    Cloud[Cloud TTS service]
    Voice[Voice selection]
    Audio[Synthesized audio]
    Playback[Audio playback]

    Text --> Router
    Router -->|local mode| Local
    Router -->|cloud mode / failover| Cloud
    Voice --> Local
    Voice --> Cloud
    Local --> Audio
    Cloud --> Audio
    Audio --> Playback
```

## Local speech generation candidates

| Candidate | Languages | Bengali | Hindi | English | Streaming | Model size | CPU | RAM | Windows | Rust | License | Notes |
|-----------|-----------|---------|-------|---------|-----------|------------|-----|-----|---------|------|---------|-------|
| Windows SAPI | System | Limited | Limited | Good | Yes | OS-provided | Low | Low | Yes | Via FFI | Proprietary | Built into Windows |
| Piper | Multi | Partial | Partial | Good | Yes | ~50-100 MB | Low | 200-500 MB | Yes | Rust | MIT | On-device TTS |
| sherpa-onnx TTS | Multi | Partial | Partial | Good | Yes | ~50-200 MB | Low | 200-500 MB | Yes | Rust | Apache | ONNX-compatible |

## Optional cloud speech generation candidates

| Candidate | Languages | Bengali | Hindi | English | Free tier | Windows | Rust | Privacy | Notes |
|-----------|-----------|---------|-------|---------|-----------|---------|------|---------|-------|
| ElevenLabs | Multi | Limited | Partial | Good | Limited | Yes | Via API | Audio sent to cloud | Opt-in, not unlimited free |
| Gemini speech | Multi | Partial | Partial | Good | Limited | Yes | Via API | Audio sent to cloud | Opt-in only |

Free model weights, free software, free API allowances, and paid hosted services are distinct. ElevenLabs or any cloud provider is not assumed to offer unlimited free speech generation.

## Local speech generation sequence

```mermaid
sequenceDiagram
    participant Brain as Mitra Brain
    participant Router as TTS router
    participant Local as Local TTS
    participant Buffer as Audio buffer
    participant Playback as Audio playback
    participant User as User

    Brain->>Router: response text + voice + language
    Router->>Local: synthesize
    Local->>Buffer: audio chunks
    Buffer->>Playback: stream audio
    Playback->>User: spoken output
```

## Cloud speech generation sequence

```mermaid
sequenceDiagram
    participant Brain as Mitra Brain
    participant Router as TTS router
    participant Consent as User consent
    participant Cloud as Cloud TTS
    participant Playback as Audio playback
    participant User as User

    Brain->>Router: response text + voice
    Router->>Consent: request cloud TTS authorization
    Consent-->>Router: authorized
    Router->>Cloud: synthesize
    Cloud->>Playback: audio stream
    Playback->>User: spoken output
```

## Streaming playback architecture

```mermaid
flowchart LR
    TTS[TTS synthesis]
    Buffer[Audio buffer]
    Playback[Audio playback]
    Cancel[Cancellation signal]
    Interrupt[Interruption / barge-in]

    TTS -->|audio chunks| Buffer
    Buffer --> Playback
    Cancel -->|stop| TTS
    Cancel -->|flush| Buffer
    Interrupt --> Cancel
```

## Speech engine fallback

```mermaid
flowchart TD
    Start[TTS request]
    LocalOK{Local TTS available?}
    CloudOK{Cloud TTS authorized?}
    Local[Use local TTS]
    Cloud[Use cloud TTS]
    Silent[Visual response only]

    Start --> LocalOK
    LocalOK -- Yes --> Local
    LocalOK -- No --> CloudOK
    CloudOK -- Yes --> Cloud
    CloudOK -- No --> Silent
```

## Voice selection and parameters

| Parameter | Description | Default |
|-----------|-------------|---------|
| Voice | Selected TTS voice | System default |
| Language-aware routing | Voice matched to response language | Enabled |
| Speech rate | Words per minute | Normal |
| Volume | Output volume | 70% |
| Pronunciation preferences | Custom pronunciations | None |
| Streaming | Stream audio as synthesized | Enabled |

## Safe handling of technical content

- Numbers, URLs, programming code, and technical terminology spoken carefully or spelled out.
- No assumption that TTS handles code or URLs naturally — may require preprocessing.

## Documentation-only boundary

No TTS code, no model downloads, no audio playback code, no cloud API credentials. All interfaces are illustrative Rust trait sketches inside Markdown only.