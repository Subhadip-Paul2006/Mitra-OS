# Speaker Recognition Architecture

**Status: PROPOSED; documentation only; no speaker recognition implemented.**
**Execution mode: documentation only.**

## Purpose

Define speaker recognition boundaries: identification vs verification vs diarization vs VAD vs speech recognition vs authentication; enrollment, verification, unknown speaker handling, spoofing resistance, and privacy. Speaker recognition is advisory and never equivalent to secure authentication.

## Speaker recognition candidates evaluated

| Candidate | Enrollment | Model size | CPU | RAM | Windows | FA rate | FR rate | License | Notes |
|-----------|------------|------------|-----|-----|---------|---------|---------|---------|-------|
| ECAPA-TDNN | Voice samples | ~50-100 MB | Moderate | 200-500 MB | Yes | Unverified | Unverified | Various | Speaker embedding |
| Speaker embeddings | Enrollment required | ~50-200 MB | Low-Moderate | 100-300 MB | Yes | Unverified | Unverified | Various | Cosine similarity |
| sherpa-onnx speaker | Enrollment required | ~50-150 MB | Low | 100-300 MB | Yes | Unverified | Unverified | Apache | ONNX-compatible |

All error rates are UNVERIFIED — no benchmarks performed.

## Distinctions

| Concept | Definition | Used for authorization? |
|---------|-----------|------------------------|
| Speaker identification | "Who is speaking?" | No — advisory only |
| Speaker verification | "Is this the claimed speaker?" | No — advisory only |
| Speaker diarization | "Who spoke when?" | No — advisory only |
| Voice activity detection | "Is someone speaking?" | No |
| Speech recognition | "What was said?" | No |
| Authentication | "Prove identity" | No — speaker recognition is not authentication |

## Speaker enrollment sequence

```mermaid
sequenceDiagram
    participant User
    participant Mic as Microphone
    participant Enroll as Enrollment
    participant Store as Voice profile store

    User->>Enroll: "Enroll my voice"
    Enroll->>User: explicit consent required
    User->>Enroll: consent given
    Enroll->>Mic: capture enrollment samples
    Mic->>Enroll: audio samples
    Enroll->>Enroll: quality checks (clarity, duration, noise)
    Enroll->>Store: encrypted voice profile
    Store-->>User: enrollment complete
```

## Speaker verification pipeline

```mermaid
flowchart TD
    Audio[Audio input]
    Embed[Speaker embedding]
    Compare{Compare to enrolled profile}
    Match{Above threshold?}
    Verified[Verified speaker]
    Unknown[Unknown speaker]
    Replay{Replay / synthetic?}

    Audio --> Embed
    Embed --> Compare
    Compare --> Match
    Match -- Yes --> Verified
    Match -- No --> Unknown
    Unknown --> Replay
    Replay -- Suspected --> Unknown
    Replay -- Clean --> Unknown
```

## Unknown speaker decision tree

```mermaid
flowchart TD
    Start[Unknown speaker]
    Op{Operation sensitivity?}
    Low[Low-sensitivity: allow with warning]
    High[High-sensitivity: require additional auth]
    Block[Block: admin operation]

    Start --> Op
    Op -- Low --> Low
    Op -- High --> High
    Op -- Admin --> Block
```

## Voice spoofing threat boundaries

```mermaid
flowchart LR
    User[Enrolled user]
    Attacker[Attacker]
    Recording[Recorded voice]
    Synthetic[Synthetic / AI voice]
    Mic[Microphone]
    Verify[Speaker verification]
    Liveness{Liveness check?}
    Accept[Accept]
    Reject[Reject]

    User --> Mic
    Attacker --> Recording
    Attacker --> Synthetic
    Recording --> Mic
    Synthetic --> Mic
    Mic --> Verify
    Verify --> Liveness
    Liveness -- Yes --> Accept
    Liveness -- No --> Reject
```

## Speaker profile lifecycle

```mermaid
stateDiagram-v2
    [*] --> NotEnrolled
    NotEnrolled --> Enrolling : user enrolls
    Enrolling --> Enrolled : profile created + encrypted
    Enrolled --> Revoked : user revokes
    Enrolled --> Deleted : user deletes profile
    Revoked --> NotEnrolled : re-enroll possible
    Deleted --> NotEnrolled : all data removed
```

## Privacy and security rules

- Explicit consent required for enrollment.
- Enrollment quality checks (clarity, duration, background noise).
- Voice profile stored encrypted; never in Graphify or Archify artifacts.
- Profile revocation and deletion supported.
- Multiple authorized speakers supported.
- Unknown speakers handled per operation sensitivity.
- Voice recognition alone never authorizes administrative operations, sensitive data access, or consequential external actions.
- Replay attack and synthetic voice exposure documented as risks, not mitigated without verification.

## Documentation-only boundary

No speaker embeddings, no enrollment UI, no verification code. All interfaces are illustrative Rust trait sketches inside Markdown only.