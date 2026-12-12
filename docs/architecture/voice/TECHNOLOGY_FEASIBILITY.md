# Technology Feasibility Matrix

**Status: PROPOSED; documentation only; no technologies selected.**
**Execution mode: documentation only.**

## Purpose

Comprehensive comparison of audio capture, playback, preprocessing, wake-word, VAD, speech recognition, speech generation, speaker recognition, resampling, and native inference candidates — with official sources, licenses, Windows/Rust support, offline availability, model size, resource requirements, language coverage, maintenance status, free-tier limits, risks, and verification status.

## Audio capture engines

| Candidate | Official repo | Official docs | License | Windows | Rust | C/C++ | Python | Offline | Model size | Resources | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------------|---------|---------|------|-------|--------|---------|------------|-----------|-------------|-----------|-------|----------|
| WASAPI | Microsoft | MSDN | Proprietary | Yes | FFI | Yes | No | Yes | N/A | Low | Active | N/A | COM complexity | Unverified |
| CPAL | CPAL repo | CPAL docs | MIT/Apache | Yes | Native | Via backend | No | Yes | N/A | Low | Active | N/A | Backend limitations | Unverified |
| Core Audio | Microsoft | MSDN | Proprietary | Yes | FFI | Yes | No | Yes | N/A | Low | Active | N/A | Low-level API | Unverified |

## Audio playback engines

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | Resources | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----------|-------------|-----------|-------|----------|
| Windows SAPI | Microsoft | Proprietary | Yes | FFI | Yes | N/A | Low | Active | N/A | Limited voices | Unverified |
| CPAL output | CPAL repo | MIT/Apache | Yes | Native | Yes | N/A | Low | Active | N/A | Backend limits | Unverified |
| Rodio | Rodio repo | MIT | Yes | Native | Yes | N/A | Low | Active | N/A | Limited features | Unverified |

## Noise suppression

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Languages | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-----------|-------------|-----------|-------|----------|
| RNNoise | xiph.org | BSD | Yes | Bindings | Yes | Small | Low | Low | N/A | Active | N/A | Limited languages | Unverified |
| WebRTC NS | WebRTC | BSD | Yes | Bindings | Yes | N/A | Low | Low | N/A | Active | N/A | Voice quality | Unverified |

## Echo cancellation

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-------------|-------------|-----------|----------|
| WebRTC AEC | WebRTC | BSD | Yes | Bindings | Yes | N/A | Moderate | Moderate | Active | N/A | Tail length limits | Unverified |

## Wake-word detection

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Custom wake word | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|------------------|-------------|-----------|----------|----------|
| Rustpotter | Picovoice | MIT | Yes | Native | Yes | Small | Low | Low | Yes (training) | Active | N/A | Training required | Unverified |
| openWakeWord | openWakeWord | MIT | Yes | Bindings | Yes | Small | Low | Low | Yes (training) | Active | N/A | Training required | Unverified |
| sherpa-onnx KWS | k2-fsa | Apache | Yes | Bindings | Yes | Small | Low | Low | Limited | Active | N/A | Limited custom | Unverified |

## Voice activity detection

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-------------|-------------|-----------|----------|
| Silero VAD | Silero | MIT | Yes | Bindings | Yes | Small | Low | Low | Active | N/A | Model download | Unverified |
| WebRTC VAD | WebRTC | BSD | Yes | Bindings | Yes | N/A | Very low | Very low | Active | N/A | Higher false positives | Unverified |
| Energy-based | N/A | MIT | Yes | Native | Yes | N/A | Minimal | Minimal | Active | N/A | Noise sensitive | Unverified |

## Speech recognition

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Languages | Bengali | Hindi | English | Code-switch | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-----------|---------|-------|---------|-------------|-------------|-----------|----------|
| whisper.cpp | ggml-org | MIT | Yes | C/Rust | Yes | 1-3 GB | Moderate | 1-4 GB | Multi | Partial | Partial | Good | Partial | Active | N/A | Large model | Unverified |
| sherpa-onnx | k2-fsa | Apache | Yes | Bindings | Yes | 50-200 MB | Low | 200-800 MB | Multi | Partial | Partial | Good | Partial | Active | N/A | ONNX deps | Unverified |
| Vosk | alphacep | Apache | Yes | Bindings | Yes | 50-500 MB | Low | 100-500 MB | Multi | Partial | Partial | Good | Limited | Active | N/A | Model quality | Unverified |
| Gemini audio | Google | Proprietary | Yes | API | No | N/A | N/A | N/A | Multi | Unverified | Unverified | Good | Unverified | Active | Limited | Cloud only, paid | Unverified |

## Speech generation

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Languages | Bengali | Hindi | English | Streaming | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-----------|---------|-------|---------|-----------|-----------|----------|----------|
| Windows SAPI | Microsoft | Proprietary | Yes | FFI | Yes | OS | Low | Low | System | Limited | Limited | Good | Yes | N/A | Limited voices | Unverified |
| Piper | Piper | MIT | Yes | Rust | Yes | 50-100 MB | Low | 200-500 MB | Multi | Partial | Partial | Good | Yes | N/A | Voice quality | Unverified |
| sherpa-onnx TTS | k2-fsa | Apache | Yes | Bindings | Yes | 50-200 MB | Low | 200-500 MB | Multi | Partial | Partial | Good | Yes | N/A | ONNX deps | Unverified |
| ElevenLabs | ElevenLabs | Proprietary | Yes | API | No | N/A | N/A | N/A | Multi | Limited | Partial | Good | Yes | Limited | Paid beyond free | Unverified |
| Gemini speech | Google | Proprietary | Yes | API | No | N/A | N/A | N/A | Multi | Partial | Partial | Good | Yes | Limited | Cloud only, paid | Unverified |

## Speaker recognition

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | FA rate | FR rate | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|---------|---------|-------------|-----------|----------|----------|
| ECAPA-TDNN | Various | Various | Yes | Bindings | Yes | 50-100 MB | Moderate | 200-500 MB | Unverified | Unverified | Active | N/A | Replay attacks | Unverified |
| Speaker embeddings | Various | Various | Yes | Bindings | Yes | 50-200 MB | Low-Mod | 100-300 MB | Unverified | Unverified | Active | N/A | Synthetic voice | Unverified |
| sherpa-onnx speaker | k2-fsa | Apache | Yes | Bindings | Yes | 50-150 MB | Low | 100-300 MB | Unverified | Unverified | Active | N/A | Limited eval | Unverified |

## Resampling

| Candidate | Official repo | License | Windows | Rust | Offline | Model size | CPU | RAM | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|---------|------------|-----|-----|-------------|-----------|----------|----------|
| Rubato | Rubato repo | MIT | Yes | Native | Yes | N/A | Low | Low | Active | N/A | Limited | Unverified |
| Native DSP | N/A | MIT | Yes | Native | Yes | N/A | Low | Low | Active | N/A | Quality trade-offs | Unverified |

## Native inference integration

| Candidate | Official repo | License | Windows | Rust | C/C++ | Python | Offline | Model size | Resources | Maintenance | Free tier | Risks | Verified |
|-----------|--------------|---------|---------|------|-------|--------|---------|------------|-----------|-------------|-----------|----------|----------|
| ONNX Runtime | Microsoft | MIT | Yes | Bindings | Yes | No | Yes | Varies | Low-Mod | Active | N/A | Native deps | Unverified |
| ggml / llama.cpp | ggml-org | MIT | Yes | C/Rust | Yes | No | Yes | Varies | Moderate | Active | N/A | Large models | Unverified |

## Feasibility notes

- Python is not proposed as a mandatory Mitra production runtime without explicit owner approval.
- Rust-first does not require rewriting mature C/C++ inference libraries from scratch; FFI bindings are acceptable.
- All candidate evaluations are UNVERIFIED until benchmarked on target hardware.

## Recommended minimal initial voice stack

| Component | Recommended | Rationale |
|-----------|-------------|-----------|
| Audio capture | WASAPI / CPAL | Native Windows, Rust bindings |
| Audio playback | Windows SAPI / Rodio | Native Windows, low overhead |
| Preprocessing | RNNoise + WebRTC AEC | Proven, low overhead |
| Wake-word | Rustpotter / openWakeWord | Lightweight, offline, custom |
| VAD | WebRTC VAD / Silero VAD | Fast, offline |
| Speech recognition | whisper.cpp / sherpa-onnx | Offline, multilingual |
| Speech generation | Windows SAPI / Piper | Local, no cloud dependency |
| Speaker recognition | Not in minimal stack | Advisory only, deferred |

## Optional advanced stack

| Component | Optional | Rationale |
|-----------|----------|-----------|
| Cloud STT | Gemini audio | Higher accuracy, requires consent |
| Cloud TTS | ElevenLabs / Gemini speech | Higher quality, requires consent |
| Speaker recognition | ECAPA-TDNN | Personalization, privacy-sensitive |
| Diarization | sherpa-onnx | Multi-speaker conversations |

All recommendations are PROPOSED until benchmarked.

## Documentation-only boundary

No technology evaluation code, no model downloads, no proof-of-concept implementations. All interfaces are illustrative Rust trait sketches inside Markdown only.