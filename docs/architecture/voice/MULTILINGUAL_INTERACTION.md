# Multilingual and Code-Switching Architecture

**Status: PROPOSED; documentation only; no multilingual support implemented.**
**Execution mode: documentation only.**

## Purpose

Define language support for English, Hindi, Bengali, Banglish, Hinglish, and mixed Bengali-Hindi-English speech: language identification, per-session/per-utterance language selection, code-switching recognition, transliteration, native-script preservation, mixed-language command normalization, and language-aware response generation.

## Supported utterances (examples)

| Language | Example utterance | Meaning |
|----------|------------------|---------|
| English | "Mitra, open Notepad." | Open Notepad |
| Bengali | "Mitra, amar kal sokale class ache, reminder set kore dao." | I have class tomorrow morning, set a reminder |
| Hindi | "Mitra, mera Google Calendar check karo." | Check my Google Calendar |
| Bengali | "Mitra, ei PDF ta summarize kore dao." | Summarize this PDF |
| English | "Mitra, research ta stop koro." | Stop the research |
| Code-switch | "Mitra, set reminder for kal subah 6 ta." | Set reminder for tomorrow morning 6 o'clock |

## Language detection timing

Three possible approaches (evaluated, none selected):
1. **Before recognition** — detect language from audio features, then route to language-specific model.
2. **After recognition** — recognize first, then detect language from transcript.
3. **Within recognition engine** — engine handles multilingual natively.

No approach is assumed to be superior without benchmarking.

## Language identification decision tree

```mermaid
flowchart TD
    Start[Utterance received]
    LangConf{Language confidence high?}
    UserPref[User preferred language]
    SessionLang[Session language]
    UtteranceLang[Per-utterance detection]
    Fallback[Fallback: English]

    Start --> LangConf
    LangConf -- Yes --> UserPref
    LangConf -- No --> SessionLang
    SessionLang -->|match| UserPref
    SessionLang -->|no match| UtteranceLang
    UtteranceLang -->|confident| UserPref
    UtteranceLang -->|uncertain| Fallback
```

## Code-switching processing flow

```mermaid
flowchart LR
    Audio[Audio input]
    STT[Speech recognition]
    LangDetect[Language detection]
    Normalize[Mixed-language normalization]
    Transliterate[Transliteration if needed]
    Intent[Intent classification]
    Response[Language-aware response]

    Audio --> STT
    STT --> LangDetect
    LangDetect --> Normalize
    Normalize --> Transliterate
    Transliterate --> Intent
    Intent --> Response
```

## Language-aware response generation

- Responses generated in the detected/user-preferred language.
- Proper names, file paths, programming identifiers, and technical terminology are **not** translated.
- Native script preserved (Bengali script for Bengali, Devanagari for Hindi, Latin for English).
- Transliteration applied only when the user requests it or when the TTS voice lacks native script support.

## Fallback behavior

When language confidence is insufficient:
- Fall back to user's preferred language.
- If no preference set, fall back to English.
- Ask user for clarification if the command is safety-critical.

## Documentation-only boundary

No language models, no transliteration tables, no language detection code. All interfaces are illustrative Rust trait sketches inside Markdown only.