# Voice Configuration

**Status: PROPOSED; documentation only; no configuration implemented.**
**Execution mode: documentation only.**

## Purpose

Define conceptual voice configuration: input/output devices, wake word, sensitivity, engines, language, profile, rates, thresholds, timeouts, retention, resource profile, emergency phrases — with precedence, validation, reload, and recovery rules.

## Configuration fields

| Field | Type | Example | Sensitive? |
|-------|------|---------|------------|
| input_device | string | "Default microphone" | No |
| output_device | string | "Default speakers" | No |
| wake_word | string | "Mitra" | No |
| wake_word_sensitivity | enum | "medium" | No |
| recognition_engine | enum | "offline" | No |
| speech_generation_engine | enum | "local" | No |
| preferred_language | string | "en" | No |
| enabled_languages | array | ["en", "hi", "bn"] | No |
| voice_profile | string | "default" | No |
| speech_rate | float | 1.0 | No |
| volume | float | 0.7 | No |
| noise_suppression | boolean | true | No |
| vad_threshold | float | 0.5 | No |
| conversation_timeout | int | 300 | No |
| audio_retention | boolean | false | No |
| offline_mode | boolean | true | No |
| cloud_fallback | boolean | false | No |
| resource_profile | enum | "ultra_lite" | No |
| emergency_stop_phrases | array | ["stop", "chup"] | No |

## Configuration example (TOML)

```toml
[voice]
input_device = "default"
output_device = "default"
wake_word = "Mitra"
wake_word_sensitivity = "medium"
recognition_engine = "offline"
speech_generation_engine = "local"
preferred_language = "en"
enabled_languages = ["en", "hi", "bn"]
speech_rate = 1.0
volume = 0.7
noise_suppression = true
vad_threshold = 0.5
conversation_timeout = 300
audio_retention = false
offline_mode = true
cloud_fallback = false
resource_profile = "ultra_lite"

[voice.emergency_stop]
phrases = ["stop", "chup", "bondho koro", "ruk jao"]
```

## Configuration rules

| Rule | Description |
|------|-------------|
| Precedence | User config > defaults > hardcoded safe values |
| Validation | Invalid values rejected at load; safe defaults applied |
| Hot-reload | Wake word, sensitivity, rate, volume eligible for hot-reload |
| Restart required | Engine changes, device changes, resource profile |
| Invalid config recovery | Fall back to last known good config; notify user |
| Safe defaults | Microphone disabled, offline mode, ultra_lite profile |
| User-specific | Per-user configuration; isolated across users |

## Security rules

- No API keys in ordinary configuration files.
- No biometric information (speaker embeddings) in configuration.
- Speaker profile references only (opaque IDs), not embedded data.

## Documentation-only boundary

No config loader, no TOML parser integration, no hot-reload mechanism implemented. All interfaces are illustrative Rust trait sketches inside Markdown only.