# Barge-In and Emergency Interruption

**Status: PROPOSED; documentation only; no interruption handling implemented.**
**Execution mode: documentation only.**

## Purpose

Define immediate interruption of Mitra's speech and ongoing tasks: emergency stop phrases, barge-in detection, cancellation propagation, self-trigger prevention, and interruption scope decision tree.

## Supported interruption phrases

| Phrase | Language | Effect |
|--------|----------|--------|
| "Mitra, stop" | English | Stop speech playback |
| "Stop speaking" | English | Stop speech playback |
| "Cancel this task" | English | Cancel current task |
| "Stop everything" | English | Cancel all eligible tasks |
| "Mitra, chup" | Bengali/Hindi | Stop speaking |
| "Mitra, bondho koro" | Bengali | Stop everything |
| "Mitra, ruk jao" | Hindi | Stop / wait |

## Interruption types

| Type | Scope | Reversible? |
|------|-------|-------------|
| Stop speech playback | TTS only | Yes |
| Cancel current inference | In-flight LLM request | Yes |
| Cancel current task | Single task | Partially — completed side effects not reversed |
| Cancel all eligible tasks | All running tasks | Partially |
| Pause background automation | Background tasks | Yes |
| Disable microphone | Audio capture | Yes |
| Emergency stop | All voice + selected runtime | No — completed actions stand |

## Barge-in sequence

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant TTS as Speech generation
    participant Playback as Audio playback
    participant STT as Speech recognition
    participant Runtime as Mitra Runtime

    TTS->>Playback: speaking
    Playback->>User: audio output
    User->>Mic: "Mitra, stop"
    Mic->>STT: interrupt phrase
    STT->>Runtime: emergency stop
    Runtime->>TTS: cancel synthesis
    Runtime->>Playback: flush buffer
    Runtime->>STT: cancel recognition
    Runtime-->>User: stopped
```

## Emergency stop sequence

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant VoiceSup as Voice supervisor
    participant Runtime as Mitra Runtime
    participant Tasks as Task manager

    User->>Mic: "Stop everything"
    Mic->>STT: emergency phrase
    STT->>VoiceSup: emergency stop
    VoiceSup->>Runtime: cancel all eligible tasks
    VoiceSup->>TTS: stop all speech
    VoiceSup->>Tasks: pause background automation
    Runtime-->>VoiceSup: cancellation confirmed
    VoiceSup-->>User: emergency stop complete
```

## Cancellation propagation

```mermaid
flowchart TD
    Trigger[Interruption trigger]
    VoiceSup[Voice supervisor]
    TTS[TTS cancellation]
    STT[STT cancellation]
    Network[Network request cancellation]
    Runtime[Runtime cancellation propagation]
    Tasks[Task cancellation]

    Trigger --> VoiceSup
    VoiceSup --> TTS
    VoiceSup --> STT
    VoiceSup --> Network
    VoiceSup --> Runtime
    Runtime --> Tasks
```

## Self-trigger prevention

Mitra must not repeatedly activate itself through its own generated speech. Proposed:
- Output-aware recognition: STT ignores audio known to be Mitra's own output.
- Acoustic echo cancellation: reference audio from TTS is subtracted from mic input.
- Ducking: reduce mic sensitivity during TTS playback.

## Interruption scope decision tree

```mermaid
flowchart TD
    Phrase[Interruption phrase]
    Scope{Scope of command?}
    Speech[Stop speech only]
    Task[Cancel current task]
    All[Cancel all eligible tasks]
    Mic[Disable microphone]
    Confirm{Ambiguous? Ask user?}

    Phrase --> Scope
    Scope -- "stop speaking" --> Speech
    Scope -- "cancel this task" --> Task
    Scope -- "stop everything" --> All
    Scope -- "disable microphone" --> Mic
    Scope -- unclear --> Confirm
    Confirm -- Yes --> Speech
    Confirm -- No --> All
```

## Limitations

- Do not promise immediate reversal of completed external actions (e.g., sent email, launched app).
- Non-voice emergency controls available through CLI, desktop, or keyboard shortcuts.

## Documentation-only boundary

No cancellation engine, no interruption detection, no TTS cancellation code. All interfaces are illustrative Rust trait sketches inside Markdown only.