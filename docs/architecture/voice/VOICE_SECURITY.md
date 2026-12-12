# Voice Privacy and Security

**Status: PROPOSED; documentation only; no security controls implemented.**
**Execution mode: documentation only.**

## Purpose

Extend the existing threat model (Phase 02 THREAT_MODEL.md, PERMISSION_MODEL.md) to cover voice-specific threats: unauthorized microphone activation, continuous surveillance, replay attacks, synthetic voice, speaker impersonation, cloud audio transmission, audio retention, embedding theft, and voice-triggered privileged execution.

## Voice security trust boundaries

| Boundary | Description |
|----------|-------------|
| Microphone access | User consent required before any capture |
| Audio processing | Local preprocessing; raw audio never leaves device by default |
| Cloud audio | Explicit authorization per transmission |
| Speaker profiles | Encrypted storage; advisory only, not authentication |
| Voice commands | All consequential actions through permission gateway |
| TTS output | Interruptible; no hidden audio |
| Model downloads | Integrity verification required |

## Audio privacy decision tree

```mermaid
flowchart TD
    Start[Audio captured]
    Consent{User consent?}
    Local[Local processing only]
    CloudAuth{Cloud authorized?}
    Cloud[Cloud processing with auth]
    Reject[Reject / text-only]

    Start --> Consent
    Consent -- No --> Reject
    Consent -- Yes --> Local
    Local --> CloudAuth
    CloudAuth -- Yes --> Cloud
    CloudAuth -- No --> Local
```

## Voice replay attack mitigation

| Threat | Mitigation (proposed, unverified) |
|--------|-----------------------------------|
| Recorded voice replay | Liveness detection; challenge-response |
| Synthetic voice attack | Spoofing detection; speaker verification threshold |
| Speaker impersonation | Multi-factor: voice + explicit confirmation |
| Background media activation | Echo cancellation; output-aware recognition |

## Sensitive command authorization

```mermaid
sequenceDiagram
    participant User
    participant STT as Speech recognition
    participant Speaker as Speaker verification
    participant Perm as Permission gateway
    participant Target as Target operation

    STT->>Speaker: verify speaker
    Speaker-->>STT: verified / unknown
    alt verified
        STT->>Perm: command + permissions
        Perm-->>STT: authorized / denied
        alt authorized
            STT->>Target: execute
        end
    else
        STT->>User: confirmation or additional auth required
    end
```

## Voice data deletion sequence

```mermaid
sequenceDiagram
    participant User
    participant VoiceSup as Voice supervisor
    participant Store as Voice profile store
    participant Cache as Audio cache
    participant Logs as Access logs

    User->>VoiceSup: delete voice data
    VoiceSup->>Store: delete voice profile
    VoiceSup->>Cache: clear audio cache
    VoiceSup->>Logs: redact access records
    VoiceSup-->>User: deletion complete
```

## Voice security threats and controls

| Threat | Control |
|--------|---------|
| Unauthorized microphone activation | Explicit consent; visible listening indicator |
| Continuous audio surveillance | No continuous recording; bounded buffers |
| Accidental recording | Push-to-talk; explicit wake-word required |
| Voice replay attacks | Liveness detection (unverified) |
| Synthetic voice attacks | Spoofing detection (unverified) |
| Speaker impersonation | Multi-factor confirmation |
| Malicious spoken commands | Permission gateway for all consequential actions |
| Background TV/media activation | Echo cancellation; output-aware recognition |
| Unauthorized cloud audio transmission | Explicit authorization per transmission |
| Audio retention leakage | Raw audio not retained by default |
| Speaker embedding theft | Encrypted profile storage |
| Cross-user voice profile leakage | User isolation |
| Malicious speech model downloads | Integrity verification; signed models |
| Audio processing DoS | Bounded execution; resource limits |
| Voice-triggered privileged execution | Permission gateway; no self-authorization |

## Microphone consent and mute

- Global mute toggle available at all times.
- Visible listening indicator when microphone is active.
- Hardware mute respected (headset mute button).
- Software mute when voice subsystem is disabled.

## Documentation-only boundary

No security controls implemented, no voice profiles stored, no audio captured. All interfaces are illustrative Rust trait sketches inside Markdown only. No voice samples or speaker embeddings are included in Graphify or Archify artifacts.