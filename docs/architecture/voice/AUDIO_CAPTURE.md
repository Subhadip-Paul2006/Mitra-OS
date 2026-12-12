# Audio Capture Architecture

**Status: PROPOSED; documentation only; no audio capture implemented.**
**Execution mode: documentation only.**

## Purpose

Define how Mitra captures microphone audio on Windows: device discovery, default device selection, sample formats, buffering, callbacks, device lifecycle, and failure recovery — all as proposed contracts, not implemented code.

## Audio capture engines evaluated

| Engine | Windows support | Rust integration | Native deps | Offline | Notes |
|--------|----------------|------------------|-------------|---------|-------|
| WASAPI | Native Windows 10/11 | Via C/C++ FFI or crate | Windows Core Audio | Yes | Low-latency, exclusive/shared modes |
| CPAL | Windows 10/11 | Native Rust crate | WASAPI backend | Yes | Cross-platform audio abstraction |
| Windows Core Audio APIs | Native Windows 10/11 | C/C++ FFI | COM interfaces | Yes | Direct device enumeration and capture |

## Microphone discovery and device selection

```mermaid
flowchart TB
    Start[App starts / user requests mic]
    Enum[Enumerate audio input devices]
    Default[Identify default communications device]
    List[Present device list to user]
    Select[User or default selection]
    Open[Open capture stream]
    Ready[Capture ready]

    Start --> Enum
    Enum --> Default
    Default --> List
    List --> Select
    Select --> Open
    Open --> Ready
```

**Device identifiers:** Windows device endpoint IDs (WASAPI IMMDevice endpoint ID strings). Default device = Windows default communications capture device. User may override via VOICE_CONFIGURATION.md.

**Sample formats:** Proposed PCM16 (16-bit integer), sample rates 16 kHz (wake-word/VAD) and 48 kHz (high-quality capture), mono or stereo, channel conversion at preprocessing stage.

## Audio buffering

```mermaid
flowchart LR
    Dev[Audio device]
    Callback[Real-time audio callback]
    Ring[Bounded audio ring buffer]
    Reader[Consumer reader]

    Dev -->|PCM frames| Callback
    Callback -->|write| Ring
    Ring -->|read| Reader

    style Ring fill:#fff3e0,stroke:#e65100,stroke-width:2px
```

**Design:** Bounded lock-free ring buffer between the real-time audio callback and consumers. Callback writes only; never blocks, allocates, or performs I/O. Reader consumes at pipeline rate. Overflow drops oldest frames (bounded memory). Underflow yields silence frames.

## Audio callbacks

Real-time callback restrictions (proposed):
- No blocking operations (mutex wait, file I/O, network).
- No memory allocation (malloc/new) inside callback.
- Minimal computation: copy to ring buffer, timestamp, return.
- All heavy processing deferred to consumer thread.

## Device lifecycle

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Enumerating : device added
    Enumerating --> Available : default device found
    Available --> Capturing : stream opened
    Capturing --> Disconnected : device removed
    Disconnected --> Available : device reconnected
    Capturing --> Error : access denied / failure
    Error --> Available : user retries / grants permission
    Error --> Disconnected : unrecoverable
```

## Device disconnection handling

| Event | Proposed behavior |
|-------|------------------|
| Microphone disconnected | Capture stream ends; ring buffer drains; voice subsystem degrades to text input; user notified |
| Default input device changes | Stream reopens on new default device; in-flight utterance aborted; user notified |
| Windows denies microphone access | Capture fails; wake-word and VAD disabled; text-only mode; permission re-prompt on user action |
| Another application uses microphone | Shared-mode capture may coexist; exclusive-mode capture fails gracefully |
| System enters sleep | Capture paused; buffers flushed; resume on wake |
| Windows session locked | Capture paused; audio processing stops; resume on unlock |

## Bluetooth / USB / built-in microphones

All enumerated as Windows audio endpoints. No device-class assumptions. Bluetooth headsets may appear/disappear dynamically; reconnection handled via device lifecycle state machine.

## Windows microphone permissions

- Capture requires Windows microphone permission per app.
- User can revoke at any time via Windows Settings > Privacy > Microphone.
- Voice subsystem checks permission before opening capture stream; reacts to revocation mid-capture.

## Documentation-only boundary

No audio capture code, no microphone access, no audio recording. All interfaces are illustrative Rust trait sketches inside Markdown only.