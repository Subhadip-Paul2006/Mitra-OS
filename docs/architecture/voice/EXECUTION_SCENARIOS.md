# Voice Execution Scenarios

**Status: PROPOSED; documentation only; no scenario implemented.**
**Execution mode: documentation only.**

## Purpose

Twenty end-to-end voice scenarios document how the Mitra Voice subsystem behaves in representative situations. Each scenario is a proposed contract, not a test of implemented behavior. All have Mermaid sequence diagrams.

## Scenario 1 — Mitra detects its wake word and opens Notepad offline

User says "Mitra, open Notepad" with no internet.

- Wake-word detector fires locally.
- VAD captures utterance.
- Offline STT transcribes locally.
- Intent classification routes to app launcher.
- Permission gateway authorizes app launch.
- Notepad opened.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant Wake as Wake-word detector
    participant VAD as VAD
    participant STT as Offline STT
    participant Intent as Intent classification
    participant Perm as Permission gateway
    participant System as Mitra System

    User->>Mic: "Mitra, open Notepad"
    Mic->>Wake: audio
    Wake->>VAD: wake word confirmed
    VAD->>STT: utterance
    STT->>Intent: transcript
    Intent->>Perm: app_launch permission
    Perm-->>Intent: authorized
    Intent->>System: open Notepad
    System-->>Intent: Notepad launched
    Intent->>User: "Notepad opened"
```

## Scenario 2 — A user speaks a Bengali command

User says "Mitra, amar kal sokale class ache, reminder set kore dao."

- Language detection identifies Bengali.
- STT transcribes in Bengali.
- Intent classification routes to reminders.
- Reminder created in user's language.
- Confirmation spoken in Bengali.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Lang as Language identification
    participant Intent as Intent classification
    participant Tasks as Mitra Tasks
    participant TTS as Speech generation
    participant Playback as Audio playback

    User->>Mic: Bengali command
    Mic->>STT: audio
    STT->>Lang: detect language
    Lang-->>STT: Bengali
    STT->>Intent: Bengali transcript
    Intent->>Tasks: create reminder
    Tasks-->>Intent: reminder created
    Intent->>TTS: Bengali confirmation
    TTS->>Playback: Bengali audio
    Playback->>User: spoken Bengali
```

## Scenario 3 — A user speaks a mixed Bengali-English command

User says "Mitra, set reminder for kal subah 6 ta."

- Code-switching detection identifies Bengali-English mix.
- STT handles mixed-language transcript.
- Intent normalizes mixed-language command.
- Reminder created for tomorrow 6 AM.
- Confirmation in mixed language or preferred language.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Lang as Language identification
    participant Norm as Command normalization
    participant Intent as Intent classification
    participant Tasks as Mitra Tasks

    User->>Mic: mixed Bengali-English command
    Mic->>STT: audio
    STT->>Lang: detect code-switching
    Lang-->>STT: Bengali-English
    STT->>Norm: normalize mixed transcript
    Norm->>Intent: normalized command
    Intent->>Tasks: create reminder
    Tasks-->>Intent: reminder created
    Intent->>User: confirmation
```

## Scenario 4 — A user creates a custom voice command

User says "Mitra, when I say 'start study mode', open my IDE and set a timer."

- Custom command registration triggered.
- Trigger phrase "start study mode" registered.
- Target capability: IDE launcher + timer.
- Permissions checked (app_launch, timer).
- Command stored in voice preference store.
- Confirmation given.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Reg as Command registration
    participant Perm as Permission gateway
    participant Store as Voice preference store

    User->>Mic: register custom command
    Mic->>STT: audio
    STT->>Reg: trigger phrase + target
    Reg->>Perm: app_launch + timer permissions
    Perm-->>Reg: authorized
    Reg->>Store: store custom command
    Store-->>Reg: stored
    Reg->>User: confirmation
```

## Scenario 5 — A user begins a multi-turn conversation

User says "Mitra, what's on my calendar today?" then follows up "And tomorrow?"

- Session created.
- First turn: calendar query, response spoken.
- Follow-up listening window opens.
- Second turn: tomorrow's calendar, context from first turn retained.
- Language continuity maintained.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Intent as Intent classification
    participant Brain as Mitra Brain
    participant Memory as Mitra Memory
    participant TTS as Speech generation
    participant Playback as Audio playback

    User->>Mic: "What's on my calendar today?"
    Mic->>STT: audio
    STT->>Intent: transcript
    Intent->>Brain: reasoning
    Brain->>Memory: preferences + context
    Brain-->>Intent: calendar response
    Intent->>TTS: synthesize
    TTS->>Playback: audio
    Playback->>User: spoken response
    Playback->>Mic: follow-up listening window
    User->>Mic: "And tomorrow?"
    Mic->>STT: audio
    STT->>Intent: transcript + context
    Intent->>Brain: reasoning with context
    Brain-->>Intent: tomorrow's calendar
    Intent->>TTS: synthesize
    TTS->>Playback: audio
    Playback->>User: spoken response
```

## Scenario 6 — A user interrupts Mitra while it is speaking

TTS is playing; user says "Mitra, stop."

- Barge-in detection fires.
- TTS synthesis cancelled.
- Audio buffer flushed.
- STT may continue for follow-up.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant TTS as Speech generation
    participant Playback as Audio playback
    participant STT as Speech recognition
    participant VoiceSup as Voice supervisor

    TTS->>Playback: speaking
    Playback->>User: audio output
    User->>Mic: "Mitra, stop"
    Mic->>STT: interrupt phrase
    STT->>VoiceSup: emergency stop
    VoiceSup->>TTS: cancel synthesis
    VoiceSup->>Playback: flush buffer
    VoiceSup-->>User: stopped
```

## Scenario 7 — A user cancels an active research task by voice

User says "Mitra, stop the research task."

- Intent classification identifies cancellation.
- Permission gateway authorizes task cancellation.
- Research task cancelled.
- Confirmation spoken.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Intent as Intent classification
    participant Perm as Permission gateway
    participant Tasks as Mitra Tasks
    participant Research as Mitra Research
    participant TTS as Speech generation

    User->>Mic: "Stop the research task"
    Mic->>STT: audio
    STT->>Intent: transcript
    Intent->>Perm: task_cancel permission
    Perm-->>Intent: authorized
    Intent->>Tasks: cancel research task
    Tasks->>Research: cancel
    Research-->>Tasks: cancelled
    Tasks-->>Intent: task cancelled
    Intent->>TTS: confirmation
    TTS->>User: spoken confirmation
```

## Scenario 8 — The microphone is disconnected during recognition

- Capture stream ends.
- Ring buffer drains.
- In-flight recognition aborted.
- User notified; text input available.

```mermaid
sequenceDiagram
    participant Mic as Microphone
    participant Capture as Audio capture
    participant STT as Speech recognition
    participant User as User

    Mic->>Capture: disconnected
    Capture->>STT: stream ended
    STT->>STT: abort recognition
    Capture-->>User: microphone unavailable
    User-->>User: text input fallback
```

## Scenario 9 — Internet connectivity fails during cloud recognition

- Cloud STT request initiated.
- Network failure detected.
- Fallback to offline STT (if model installed).
- If no offline model, degrade to text input.

```mermaid
sequenceDiagram
    participant STT as Speech recognition
    participant Network as Network monitor
    participant Cloud as Cloud STT
    participant Offline as Offline STT
    participant User as User

    STT->>Cloud: stream audio
    Cloud->>Network: connection lost
    Network-->>STT: offline
    STT->>Offline: fallback recognition
    alt offline model available
        Offline-->>STT: transcript
        STT->>User: result
    else no offline model
        STT->>User: text input only
    end
```

## Scenario 10 — All eligible cloud voice quotas are exhausted

- Cloud STT/TTS request attempted.
- Quota exhausted response.
- Fallback to local/offline path.
- User notified of quota status.

```mermaid
sequenceDiagram
    participant STT as Speech recognition
    participant Cloud as Cloud STT
    participant Quota as Quota manager
    participant Offline as Offline STT
    participant User as User

    STT->>Cloud: recognition request
    Cloud->>Quota: check quota
    Quota-->>Cloud: exhausted
    Cloud-->>STT: quota exceeded
    STT->>Offline: fallback
    Offline-->>STT: transcript (or unavailable)
    STT->>User: result or quota notice
```

## Scenario 11 — An unknown speaker requests a sensitive operation

- Speaker verification: unknown speaker.
- Sensitive operation detected (e.g., medical data access).
- Additional authentication required.
- Operation blocked until authenticated.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Speaker as Speaker verification
    participant Perm as Permission gateway
    participant Target as Sensitive operation

    User->>Mic: sensitive request
    Mic->>STT: audio
    STT->>Speaker: verify speaker
    Speaker-->>STT: unknown speaker
    STT->>Perm: sensitive operation
    Perm-->>STT: additional auth required
    STT->>User: authentication required
```

## Scenario 12 — A recorded voice attempts to impersonate the user

- Audio captured from speaker.
- Speaker verification compares to enrolled profile.
- Liveness/spoofing detection flags replay.
- Request rejected or additional auth required.

```mermaid
sequenceDiagram
    participant Attacker
    participant Recording as Recorded voice
    participant Mic as Microphone
    participant Speaker as Speaker verification
    participant Liveness as Liveness check
    participant Perm as Permission gateway

    Attacker->>Recording: play recorded voice
    Recording->>Mic: audio
    Mic->>Speaker: verify speaker
    Speaker->>Liveness: replay check
    Liveness-->>Speaker: suspected replay
    Speaker-->>Perm: rejected
    Perm-->>Attacker: access denied
```

## Scenario 13 — A 4 GB device cannot admit a large speech model

- Resource admission check before model load.
- Available RAM below threshold.
- Model loading denied.
- Lightweight fallback used (e.g., Windows SAPI for TTS, text input for STT).

```mermaid
sequenceDiagram
    participant VoiceSup as Voice supervisor
    participant Admission as Resource admission
    participant Model as Speech model
    participant Fallback as Lightweight fallback
    participant User as User

    VoiceSup->>Admission: request model load
    Admission->>Admission: check RAM (4 GB)
    Admission-->>VoiceSup: admission denied
    VoiceSup->>Fallback: use lightweight path
    Fallback-->>VoiceSup: fallback active
    VoiceSup->>User: reduced capability notice
```

## Scenario 14 — Mitra receives its own generated speech through the microphone

- TTS audio plays through speakers.
- Mic picks up TTS output.
- Output-aware recognition / echo cancellation subtracts reference audio.
- No self-trigger loop.

```mermaid
sequenceDiagram
    participant TTS as Speech generation
    participant Playback as Audio playback
    participant Spk as Speakers
    participant Mic as Microphone
    participant AEC as Echo cancellation
    participant STT as Speech recognition
    participant VoiceSup as Voice supervisor

    TTS->>Playback: audio
    Playback->>Spk: spoken output
    Spk->>Mic: audio feedback
    Mic->>AEC: audio + reference
    TTS->>AEC: reference audio
    AEC-->>STT: filtered audio (self-speech removed)
    STT-->>VoiceSup: no wake word detected
```

## Scenario 15 — A user disables microphone access

- Global mute toggled.
- Capture stream closed.
- Wake-word and VAD disabled.
- Voice subsystem degrades to text input.
- User notified.

```mermaid
sequenceDiagram
    participant User
    participant VoiceSup as Voice supervisor
    participant Capture as Audio capture
    participant Wake as Wake-word detector
    participant VAD as VAD

    User->>VoiceSup: disable microphone
    VoiceSup->>Capture: close stream
    VoiceSup->>Wake: disable
    VoiceSup->>VAD: disable
    VoiceSup-->>User: microphone disabled
    User-->>User: text input only
```

## Scenario 16 — A user deletes an enrolled speaker profile

- User requests profile deletion.
- Encrypted voice profile removed from restricted memory.
- Enrollment data purged.
- Confirmation given.

```mermaid
sequenceDiagram
    participant User
    participant VoiceSup as Voice supervisor
    participant Store as Voice profile store (restricted)
    participant Restricted as Restricted memory

    User->>VoiceSup: delete speaker profile
    VoiceSup->>Store: delete profile
    Store->>Restricted: purge encrypted data
    Restricted-->>Store: purged
    Store-->>VoiceSup: deleted
    VoiceSup-->>User: profile deleted
```

## Scenario 17 — A user switches from English to Bengali mid-conversation

- Language detection identifies switch.
- STT routes to Bengali recognition.
- Response generated in Bengali.
- Language continuity maintained for Bengali.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant Lang as Language identification
    participant Intent as Intent classification
    participant TTS as Speech generation
    participant Playback as Audio playback

    User->>Mic: English then Bengali
    Mic->>STT: audio
    STT->>Lang: detect language switch
    Lang-->>STT: Bengali
    STT->>Intent: Bengali transcript
    Intent->>Intent: process in Bengali
    Intent->>TTS: Bengali response
    TTS->>Playback: Bengali audio
    Playback->>User: spoken Bengali
```

## Scenario 18 — A user requests a calendar reminder while offline

- Offline mode active.
- Local calendar access available.
- Reminder created locally.
- Sync deferred until online.
- Confirmation spoken.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Offline STT
    participant Intent as Intent classification
    participant Tasks as Mitra Tasks
    participant Calendar as Local calendar
    participant TTS as Speech generation

    User->>Mic: "Remind me to call tomorrow"
    Mic->>STT: audio
    STT->>Intent: transcript
    Intent->>Tasks: create reminder
    Tasks->>Calendar: store locally
    Calendar-->>Tasks: stored
    Tasks-->>Intent: reminder created
    Intent->>TTS: confirmation
    TTS->>User: spoken confirmation
```

## Scenario 19 — A user enters gaming mode while voice services are active

- Gaming mode detected.
- Voice resource profile shifts to minimal.
- Background audio processing reduced.
- Push-to-talk preferred over wake-word.
- Non-urgent voice tasks deferred.

```mermaid
sequenceDiagram
    participant User
    participant System as Mitra System
    participant VoiceSup as Voice supervisor
    participant Wake as Wake-word detector
    participant STT as Speech recognition

    User->>System: enter gaming mode
    System->>VoiceSup: gaming mode active
    VoiceSup->>Wake: reduce sensitivity / disable
    VoiceSup->>STT: defer non-urgent
    VoiceSup-->>User: gaming mode - voice reduced
```

## Scenario 20 — A user requests emergency stop while multiple tasks are running

- Emergency stop phrase detected.
- Voice supervisor cancels all eligible tasks.
- TTS stopped, buffers flushed.
- Background automation paused.
- Confirmation given; completed actions not reversed.

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant STT as Speech recognition
    participant VoiceSup as Voice supervisor
    participant TTS as Speech generation
    participant Tasks as Mitra Tasks
    participant Automation as Automation engine

    User->>Mic: "Stop everything"
    Mic->>STT: emergency phrase
    STT->>VoiceSup: emergency stop
    VoiceSup->>TTS: stop all speech
    VoiceSup->>Tasks: cancel all eligible tasks
    VoiceSup->>Automation: pause background
    Tasks-->>VoiceSup: tasks cancelled
    Automation-->>VoiceSup: automation paused
    VoiceSup-->>User: emergency stop complete
```

## Documentation-only boundary

No scenario code, no test harness, no runtime behavior. All sequences are proposed contracts in Markdown only.