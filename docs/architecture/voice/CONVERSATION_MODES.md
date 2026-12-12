# Conversation Modes Architecture

**Status: PROPOSED; documentation only; no conversation modes implemented.**
**Execution mode: documentation only.**

## Purpose

Define voice conversation modes: command, conversation, dictation, research, coding, quiet, and push-to-talk — with session lifecycle, timeouts, follow-up listening, context retrieval, interruption, language continuity, mode switching, user feedback, and privacy boundaries.

## Voice conversation state machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> CommandMode : wake word or push-to-talk
    Idle --> ConversationMode : conversation initiated
    CommandMode --> CommandMode : another command
    CommandMode --> ConversationMode : follow-up enabled
    CommandMode --> Idle : timeout / explicit exit
    ConversationMode --> ConversationMode : next turn
    ConversationMode --> DictationMode : dictation requested
    ConversationMode --> ResearchMode : research requested
    ConversationMode --> CodingMode : coding requested
    ConversationMode --> QuietMode : quiet mode enabled
    ConversationMode --> Idle : inactivity timeout
    DictationMode --> ConversationMode : dictation complete
    ResearchMode --> ConversationMode : research complete
    CodingMode --> ConversationMode : coding complete
    QuietMode --> ConversationMode : quiet mode disabled
    PushToTalkMode --> Idle : button released
```

## Interaction mode switching

```mermaid
flowchart TD
    Current[Current mode]
    NewMode{Requested mode}
    Command[Command mode]
    Conversation[Conversation mode]
    Dictation[Dictation mode]
    Research[Research mode]
    Coding[Coding mode]
    Quiet[Quiet mode]
    PushToTalk[Push-to-talk mode]

    Current --> NewMode
    NewMode -- Command --> Command
    NewMode -- Conversation --> Conversation
    NewMode -- Dictation --> Dictation
    NewMode -- Research --> Research
    NewMode -- Coding --> Coding
    NewMode -- Quiet --> Quiet
    NewMode -- PushToTalk --> PushToTalk
```

## Multi-turn conversation sequence

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant VAD as VAD
    participant STT as Speech recognition
    participant Intent as Intent classification
    participant Brain as Mitra Brain
    participant Memory as Mitra Memory
    participant TTS as Speech generation
    participant Playback as Audio playback

    User->>Mic: "Mitra, what's on my calendar?"
    Mic->>VAD: audio
    VAD->>STT: utterance
    STT->>Intent: transcript + language
    Intent->>Brain: reasoning request
    Brain->>Memory: preferences + context
    Memory-->>Brain: voice preferences
    Brain-->>Intent: response
    Intent->>TTS: synthesize
    TTS->>Playback: audio
    Playback->>User: spoken response
    Playback->>VAD: follow-up listening window
    VAD-->>Mic: listen for follow-up
```

## Session lifecycle

| Concept | Proposed value | Notes |
|---------|---------------|-------|
| Session identifier | UUID per conversation | Correlates turns |
| Session lifecycle | Start → active → idle → end | Timeout-driven |
| Conversation timeout | Configurable (default 5 min) | Inactivity ends session |
| Follow-up listening | Configurable window (default 3 s) | After TTS completes |
| Context retrieval | From Phase 04 memory | User preferences + history |
| Response interruption | Barge-in supported | Immediate TTS cancellation |
| Language continuity | Same language across turns | Until changed |
| Mode switching | User-triggered or contextual | Explicit preferred |
| User feedback | Explicit or implicit | Correction, rephrase |

## Privacy boundaries

- No continuous audio transmission during open conversation.
- Audio processed in bounded windows; not streamed continuously to cloud.
- Context retrieved from memory, not re-captured from prior turns without consent.
- Session data subject to user-controlled deletion.

## Documentation-only boundary

No conversation state machine, no session manager, no context integration code. All interfaces are illustrative Rust trait sketches inside Markdown only.