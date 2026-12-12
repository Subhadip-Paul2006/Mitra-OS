# Audio and Voice Hardware

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design audio and voice hardware integration for Mitra System on Windows, integrating with Phase 05 voice architecture. Cover microphone discovery, speaker discovery, device selection, audio input monitoring, output device selection, volume controls, mute state, device hotplug detection, and audio session handling.

Evaluate relevant Windows audio APIs. Define privacy controls for microphone activation. Do not assume every device exposes the same controls.

## Audio device discovery

1. Enumerate audio endpoints via Windows Core Audio APIs (IMMDeviceEnumerator).
2. Distinguish input (microphone) and output (speaker/headset) devices.
3. Return device metadata: ID, name, type, state (active/unplugged/disabled), form factor.
4. Handle device enumeration failures gracefully; report limitation.

## Device selection

1. User selects preferred input/output device; stored as user preference.
2. Default Windows device used if no user preference set.
3. Device selection persisted per user session.
4. Invalid or disconnected device falls back to system default.

## Audio input monitoring

1. Microphone input level monitoring only with explicit user consent.
2. Audio levels reported as normalized values (0.0–1.0); no raw audio captured.
3. No audio recording or transcription without separate authorization.
4. Input monitoring paused when microphone is muted by user or system.

## Output device selection

1. Set default output device via Windows Core Audio (IMMDevice::SetDefaultEndpoint).
2. Requires interactive approval for system-wide default change.
3. Per-application output device selection where supported.
4. Device change published as system event.

## Volume controls

1. Read volume via IAudioEndpointVolume interface.
2. Set volume with user approval; incremental changes preferred.
3. Per-session volume control (ISimpleAudioVolume) for Mitra's own audio.
4. Volume changes published as system events.

## Mute state

1. Read microphone mute state via IAudioEndpointVolume::GetMute.
2. Mute/unmute microphone with explicit user consent.
3. System mute respected; no unmute without consent.
4. Mute state changes published as system events.

## Device hotplug detection

1. Subscribe to device change notifications via WM_DEVICECHANGE.
2. Detect microphone/speaker connection and disconnection.
3. On disconnection: fallback to system default; publish event.
4. On connection: offer to use new device; user must approve.

## Audio session handling

1. Enumerate audio sessions via IAudioSessionEnumerator.
2. Identify sessions by process name and ID.
3. Per-session volume/mute control for Mitra-owned sessions only.
4. Other sessions read-only; no control of other applications' audio.

## Privacy controls

| Control | Policy |
|---------|--------|
| Microphone activation | Explicit user consent required; visual/audio indicator where possible |
| Audio recording | Not performed without separate authorization |
| Audio level monitoring | Only with consent; normalized values only |
| Device enumeration | Read-only; no consent required |
| Volume/mute changes | Interactive approval required |
| Audio session inspection | Read-only; session metadata only |

No automatic microphone or camera activation. Microphone state is always visible to the user.

## Windows audio APIs evaluated

| API | Purpose | Stability | Rust integration |
|-----|---------|-----------|------------------|
| IMMDeviceEnumerator | Device enumeration | Stable | `windows` crate |
| IAudioEndpointVolume | Volume/mute control | Stable | `windows` crate |
| IAudioSessionEnumerator | Session enumeration | Stable | `windows` crate (COM) |
| IAudioSessionControl | Session control | Stable | `windows` crate (COM) |
| WASAPI | Low-level audio | Stable | Complex; avoided |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI and COM boundaries.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — microphone privacy.
- [SYSTEM_EVENTS.md](SYSTEM_EVENTS.md) — audio device events.

## Documentation-only boundary

No audio device adapter, volume control, or microphone management exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.