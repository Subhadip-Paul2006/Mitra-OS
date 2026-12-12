# Offline Voice Architecture

**Status: PROPOSED; documentation only; no offline voice implemented.**
**Execution mode: documentation only.**

## Purpose

Classify voice capabilities by offline support: fully offline, offline after model installation, offline using cached information, online required, temporarily unavailable. Define fallback behavior when local speech models are not installed.

## Offline voice capability matrix

| Capability | Fully offline | Offline after model install | Offline cached | Online required | Temporarily unavailable |
|------------|--------------|----------------------------|----------------|-----------------|------------------------|
| Wake-word detection | Yes | — | — | — | — |
| Push-to-talk | Yes | — | — | — | — |
| Basic speech recognition (offline engine) | — | Yes | — | — | — |
| Registered local commands | Yes | — | — | — | — |
| Application launching | Yes | — | — | — | — |
| Local reminders | Yes | — | — | — | — |
| Local calendar access | Yes | — | — | — | — |
| System status | Yes | — | — | — | — |
| Local speech generation (SAPI) | Yes | — | — | — | — |
| Task cancellation | Yes | — | — | — | — |
| Emergency stop | Yes | — | — | — | — |
| Cloud speech recognition | — | — | — | Yes | — |
| Cloud speech generation | — | — | — | Yes | — |
| Multilingual recognition (accurate) | — | Yes | — | — | — |
| Speaker recognition | — | Yes | — | — | — |
| Connected app sync | — | — | — | Yes | — |

## Offline command execution

```mermaid
flowchart TD
    Start[Voice command]
    Offline{Offline?}
    LocalOK{Local model installed?}
    Local[Execute locally]
    Install[Prompt: install model]
    Fallback[Fallback: text input / deferred]
    Unavailable[Temporarily unavailable]

    Start --> Offline
    Offline -- Yes --> LocalOK
    Offline -- No --> Unavailable
    LocalOK -- Yes --> Local
    LocalOK -- No --> Install
    Install -- User installs --> Local
    Install -- User declines --> Fallback
```

## Cloud service failure fallback

```mermaid
flowchart TD
    Start[Cloud voice request]
    Network{Network available?}
    Quota{Quota available?}
    Local[Use offline fallback]
    Degrade[Degrade gracefully]
    Unavail[Voice temporarily unavailable]

    Start --> Network
    Network -- No --> Local
    Network -- Yes --> Quota
    Quota -- No --> Local
    Quota -- Yes --> Cloud[Use cloud]
    Cloud -->|failure| Local
    Local -->|no local fallback| Degrade
    Degrade --> Unavail
```

## Network recovery workflow

```mermaid
sequenceDiagram
    participant Voice as Voice subsystem
    participant Network as Network monitor
    participant Cloud as Cloud voice service
    participant User as User

    Voice->>Network: request cloud operation
    Network-->>Voice: offline
    Voice->>Voice: use offline fallback
    Network->>Network: monitor connectivity
    Network->>Voice: connectivity restored
    Voice->>Cloud: retry pending operations
    Cloud-->>Voice: success
    Voice->>User: operation complete
```

## Fallback when local model not installed

- Wake-word and push-to-talk remain available (lightweight).
- Speech recognition falls back to text input.
- Speech generation falls back to Windows SAPI (OS-provided) or visual-only response.
- User is prompted to install offline models; installation is optional.
- No assumption that offline multilingual recognition is accurate on every device.

## Documentation-only boundary

No offline model installer, no capability checker, no fallback logic implemented. All interfaces are illustrative Rust trait sketches inside Markdown only.