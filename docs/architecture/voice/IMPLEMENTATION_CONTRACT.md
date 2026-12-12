# Voice Implementation Contract

**Status: PROPOSED; documentation only; no implementation authorized.**
**Execution mode: documentation only.**

## Purpose

Define the future implementation contract for Mitra Voice: module boundaries, illustrative Rust traits, audio frame contracts, device interfaces, wake-word/VAD/STT/TTS/speaker contracts, custom command schemas, conversation state contracts, cancellation semantics, runtime integration, resource admission, privacy and security invariants, native FFI boundaries, error classifications, required tests, required benchmarks, and implementation ordering.

All code examples remain inside Markdown. No executable components are created.

## Proposed module boundaries

| Module | Responsibility |
|--------|---------------|
| `mitra_voice_audio` | Audio capture, playback, device management, ring buffers |
| `mitra_voice_preprocess` | Noise suppression, echo cancellation, AGC, resampling |
| `mitra_voice_wake` | Wake-word detection, sensitivity, pre-roll |
| `mitra_voice_vad` | Voice activity detection, endpointing |
| `mitra_voice_stt` | Speech recognition gateway, offline/cloud routing |
| `mitra_voice_tts` | Speech generation gateway, local/cloud routing |
| `mitra_voice_speaker` | Speaker recognition, enrollment, verification |
| `mitra_voice_cmd` | Custom command registry, matching, execution |
| `mitra_voice_conv` | Conversation modes, session management |
| `mitra_voice_barge` | Barge-in, emergency stop, cancellation |
| `mitra_voice_resources` | Resource profiles, model admission, degradation |
| `mitra_voice_privacy` | Microphone consent, audio retention, data deletion |
| `mitra_voice_config` | Voice configuration schema, validation |
| `mitra_voice_observability` | Metrics, benchmarks, dashboards |

## Illustrative Rust traits

```rust
/// Audio capture interface
pub trait AudioCapture: Send + Sync {
    type Error;
    async fn enumerate_devices(&self) -> Result<Vec<AudioDevice>, Self::Error>;
    async fn open_stream(&self, device: AudioDevice) -> Result<AudioStream, Self::Error>;
    fn read_frames(&self, buffer: &mut [i16]) -> Result<usize, Self::Error>;
}

/// Audio playback interface
pub trait AudioPlayback: Send + Sync {
    type Error;
    async fn play(&self, audio: &[i16]) -> Result<(), Self::Error>;
    fn stop(&self) -> Result<(), Self::Error>;
    fn flush(&self) -> Result<(), Self::Error>;
}

/// Wake-word detector interface
pub trait WakeWordDetector: Send + Sync {
    type Error;
    fn process_frame(&self, frame: &[i16]) -> Result<Option<WakeWordEvent>, Self::Error>;
    fn set_sensitivity(&mut self, level: Sensitivity) -> Result<(), Self::Error>;
}

/// Voice activity detector interface
pub trait VoiceActivityDetector: Send + Sync {
    type Error;
    fn process_frame(&self, frame: &[i16]) -> Result<VADState, Self::Error>;
}

/// Speech recognizer interface
pub trait SpeechRecognizer: Send + Sync {
    type Error;
    async fn recognize(&self, audio: AudioStream) -> Result<RecognitionResult, Self::Error>;
    async fn cancel(&self, request_id: &str) -> Result<(), Self::Error>;
}

/// Speech synthesizer interface
pub trait SpeechSynthesizer: Send + Sync {
    type Error;
    async fn synthesize(&self, text: &str, voice: VoiceConfig) -> Result<AudioStream, Self::Error>;
    fn cancel(&self, request_id: &str) -> Result<(), Self::Error>;
}

/// Speaker verifier interface
pub trait SpeakerVerifier: Send + Sync {
    type Error;
    async fn enroll(&self, samples: &[AudioSample]) -> Result<SpeakerProfile, Self::Error>;
    async fn verify(&self, audio: &[i16], profile: &SpeakerProfile) -> Result<VerificationResult, Self::Error>;
}

/// Voice command router interface
pub trait VoiceCommandRouter: Send + Sync {
    type Error;
    fn register(&mut self, command: VoiceCommand) -> Result<(), Self::Error>;
    fn match_command(&self, transcript: &str) -> Result<Option<MatchedCommand>, Self::Error>;
}

/// Voice session manager interface
pub trait VoiceSessionManager: Send + Sync {
    type Error;
    async fn start_session(&self) -> Result<SessionId, Self::Error>;
    async fn end_session(&self, session: SessionId) -> Result<(), Self::Error>;
}

/// Voice supervisor interface
pub trait VoiceSupervisor: Send + Sync {
    type Error;
    fn emergency_stop(&self) -> Result<(), Self::Error>;
    fn cancel_all_tasks(&self) -> Result<(), Self::Error>;
}
```

## Audio frame contracts

| Field | Type | Description |
|-------|------|-------------|
| samples | Vec<i16> | PCM16 audio samples |
| sample_rate | u32 | Samples per second (16000, 48000) |
| channels | u16 | Channel count (1 mono, 2 stereo) |
| timestamp | u64 | Capture timestamp |
| sequence | u64 | Frame sequence number |

## Audio device interfaces

| Interface | Method | Purpose |
|-----------|--------|---------|
| AudioDevice | id() | Device endpoint ID |
| AudioDevice | name() | Human-readable name |
| AudioDevice | is_default() | Default device flag |
| AudioStream | read() | Read PCM frames |
| AudioStream | close() | Close stream |

## Wake-word contracts

| Contract | Description |
|----------|-------------|
| WakeWordEvent | Detected wake word + confidence + timestamp |
| Sensitivity | Low/Medium/High detection threshold |
| PreRoll | Buffered audio before wake confirmation |

## VAD contracts

| Contract | Description |
|----------|-------------|
| VADState | Speech / Silence / Uncertain |
| Endpoint | Speech segment with start/end timestamps |

## Speech recognition contracts

| Contract | Description |
|----------|-------------|
| RecognitionResult | Transcript, language, segments, confidence, engine, error |
| RecognitionRequest | Audio, language hint, partial results enabled |
| CancellationToken | Request reference for cancellation |

## Speech generation contracts

| Contract | Description |
|----------|-------------|
| SynthesisResult | Audio stream, voice, language, duration |
| VoiceConfig | Voice ID, rate, volume, language |
| SynthesisRequest | Text, voice config, streaming enabled |

## Speaker recognition contracts

| Contract | Description |
|----------|-------------|
| SpeakerProfile | Encrypted embedding + metadata |
| VerificationResult | Verified / Unknown / Suspected spoof + confidence |
| EnrollmentResult | Profile created + quality metrics |

## Custom command schemas

| Field | Type | Description |
|-------|------|-------------|
| id | String | Command identifier |
| display_name | String | Human-readable name |
| trigger_phrases | Vec<String> | Trigger phrases |
| supported_languages | Vec<String> | Language codes |
| target_capability | String | Target subsystem |
| parameters | Vec<Param> | Extracted parameters |
| required_permissions | Vec<String> | Required permissions |
| confirmation_policy | Enum | None / User / Always |
| offline_eligible | bool | Can run offline |
| execution_constraints | Vec<String> | Constraints |
| enabled | bool | Command active |

## Conversation state contracts

| Field | Type | Description |
|-------|------|-------------|
| session_id | String | Unique session ID |
| mode | Enum | Command/Conversation/Dictation/etc. |
| language | String | Current language |
| context | Map | Conversation context |
| timeout | u64 | Inactivity timeout |
| created_at | u64 | Session start |

## Cancellation semantics

- Cancellation tokens propagate from voice interruption to all subsystems.
- TTS cancellation: stop synthesis, flush buffer.
- STT cancellation: stop recognition, discard partial.
- Task cancellation: cancel eligible tasks, completed side effects not reversed.
- Network cancellation: abort in-flight cloud requests.
- Emergency stop: cancel all voice + selected runtime tasks.

## Runtime integration

Voice subsystem integrates through Mitra Core permission gateway. All consequential voice actions require authorization. Voice does not bypass the runtime permission gateway.

## Resource admission

Before model activation, resource admission checks available RAM and CPU. If denied, model remains unloaded and feature degrades gracefully.

## Privacy invariants

- No microphone access without explicit consent.
- Raw audio not retained by default.
- No audio transmitted to cloud without explicit authorization.
- Speaker profiles stored encrypted in restricted memory.
- Voice data subject to user-controlled deletion.

## Security invariants

- Voice recognition does not independently authorize privileged operations.
- Speaker recognition is advisory, not authentication.
- All consequential actions pass through permission gateway.
- Emergency stop works without cloud inference.
- Model downloads require integrity verification.

## Native FFI boundaries

| Boundary | Direction | Purpose |
|----------|-----------|---------|
| WASAPI | Rust → Windows COM | Audio capture |
| Windows SAPI | Rust → Windows COM | Speech synthesis |
| Core Audio | Rust → Windows COM | Device enumeration |
| ONNX Runtime | Rust → C | Inference bindings |
| whisper.cpp | Rust → C++ | Offline STT |

## Error classifications

| Error type | Description | Recovery |
|------------|-------------|----------|
| AudioDeviceError | Device unavailable | Fallback to default device |
| PermissionDenied | Microphone denied | Text input mode |
| ModelLoadError | Model failed to load | Lightweight fallback |
| RecognitionError | STT failed | Retry or text input |
| SynthesisError | TTS failed | Visual response |
| QuotaExceeded | Cloud quota exhausted | Offline fallback |
| CancellationRequested | Operation cancelled | Graceful shutdown |
| ResourceExhausted | RAM/CPU insufficient | Degrade gracefully |

## Required tests

- Audio capture device enumeration (unit).
- Ring buffer overflow/underflow (unit).
- Wake-word detection with known audio (unit).
- VAD endpointing accuracy (unit).
- STT offline recognition (integration).
- TTS synthesis and cancellation (integration).
- Speaker verification false acceptance/rejection (integration).
- Custom command matching ambiguity (unit).
- Emergency stop propagation (integration).
- Permission gateway integration (integration).
- Resource admission denial (unit).

## Required benchmarks

- Wake-word detection latency (UNVERIFIED).
- Speech recognition latency (UNVERIFIED).
- TTS real-time factor (UNVERIFIED).
- Interruption latency (UNVERIFIED).
- CPU utilization (UNVERIFIED).
- Peak / idle RAM (UNVERIFIED).
- Model loading/unloading time (UNVERIFIED).

All benchmarks: UNVERIFIED — no measurements performed.

## Future implementation ordering (M1–M8)

| Phase | Module | Description |
|-------|--------|-------------|
| M1 | mitra_voice_audio | Audio capture and playback foundations |
| M2 | mitra_voice_preprocess | Noise suppression, echo cancellation, AGC |
| M3 | mitra_voice_wake + mitra_voice_vad | Wake-word and VAD |
| M4 | mitra_voice_stt | Offline speech recognition |
| M5 | mitra_voice_tts | Local speech generation |
| M6 | mitra_voice_cmd + mitra_voice_conv | Custom commands and conversation modes |
| M7 | mitra_voice_barge + mitra_voice_resources | Interruption and resource management |
| M8 | mitra_voice_privacy + mitra_voice_config + mitra_voice_observability | Privacy, configuration, observability |

Speaker recognition and cloud integration deferred beyond M8.

## Documentation-only boundary

All traits and contracts are illustrative Rust sketches inside Markdown. No executable components, no crate creation, no Cargo changes. Implementation NOT AUTHORIZED.