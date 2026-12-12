# Voice Personalization and Memory Integration

**Status: PROPOSED; documentation only; no personalization implemented.**
**Execution mode: documentation only.**

## Purpose

Integrate voice with Phase 04 memory architecture: voice preferences (language, voice, rate, volume, pronunciation, wake words, commands, conversation style, quiet hours, interaction mode), distinction between preferences and biometric speaker profiles, consent boundaries, and integration with restricted memory.

## Voice personalization architecture

```mermaid
flowchart TB
    User[User]
    PrefStore[Voice preference store]
    Memory[Mitra Memory Phase 04]
    Restricted[Restricted memory domain]
    VoiceSub[Voice subsystem]

    User -->|set preferences| PrefStore
    PrefStore -->|read/write| Memory
    Memory -.->|medical/biometric| Restricted
    VoiceSub -->|retrieve preferences| PrefStore
    VoiceSub -->|speaker profile| Restricted
```

## Voice preferences (ordinary memory)

| Preference | Type | Consent required? | Memory domain |
|------------|------|-------------------|---------------|
| Preferred language | String | No | General |
| Preferred speaking voice | String | No | General |
| Speech rate | Float | No | General |
| Volume | Float | No | General |
| Pronunciation preferences | Map | No | General |
| Custom wake words | String list | No | General |
| Custom commands | Config list | No | General |
| Conversation style | Enum | No | General |
| Quiet hours | Time range | No | General |
| Preferred interaction mode | Enum | No | General |
| Frequently used commands | String list | No | General |

## Biometric speaker profiles (restricted memory)

| Data | Type | Consent required? | Memory domain |
|------|------|-------------------|---------------|
| Speaker embedding | Binary | Yes (explicit) | Restricted (encrypted) |
| Voice profile metadata | Map | Yes | Restricted (encrypted) |
| Enrollment audio | Not retained | N/A | Not stored |

Biometric voice information is **never** stored as ordinary conversational memory. It resides only in the restricted memory domain (Phase 04 RESTRICTED_MEMORY.md) with separate authorization and encryption.

## Preference retrieval sequence

```mermaid
sequenceDiagram
    participant VoiceSub as Voice subsystem
    participant PrefStore as Voice preference store
    participant Memory as Mitra Memory
    participant Restricted as Restricted memory

    VoiceSub->>PrefStore: read voice preferences
    PrefStore->>Memory: query general memory
    Memory-->>PrefStore: preferences
    VoiceSub->>PrefStore: read speaker profile (optional)
    PrefStore->>Restricted: query restricted memory (separate auth)
    Restricted-->>PrefStore: encrypted profile
    PrefStore-->>VoiceSub: preferences + profile
```

## Conflict resolution

- Conflicting preferences resolved by recency (latest write wins).
- User explicitly set preferences override inferred preferences.
- Voice preferences do not override restricted memory boundaries.

## User profile isolation

- Preferences are per-user, never shared across users.
- Speaker profiles are isolated per enrolled user.
- Cross-user leakage prevented by memory isolation.

## Preference deletion

- User can delete any voice preference at any time.
- Deletion propagates to memory store, cache, and derived responses.
- Speaker profile deletion removes encrypted biometric data.

## Restricted memory boundaries

- Medical voice data (if any) routes to restricted memory.
- Speaker enrollments are restricted domain.
- No voice data transmitted to AI providers without explicit consent.

## Documentation-only boundary

No preference store, no memory integration, no speaker profile storage implemented. All interfaces are illustrative Rust trait sketches inside Markdown only.