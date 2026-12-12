# Emergency Handling — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Design safety-first emergency handling behavior for requests involving potentially life-threatening symptoms. Mitra Health presents appropriate emergency guidance and encourages contacting qualified emergency services. It does NOT autonomously diagnose emergencies or contact emergency services.

## Emergency symptoms handled

| # | Emergency symptom | Guidance approach |
|---|-------------------|-------------------|
| 1 | Chest pain | Present guidance; encourage contacting qualified emergency services immediately |
| 2 | Stroke-like symptoms | Present guidance (facial droop, arm weakness, speech difficulty); encourage emergency contact |
| 3 | Severe breathing difficulty | Present guidance; encourage contacting qualified emergency services |
| 4 | Loss of consciousness | Present guidance; encourage emergency contact |
| 5 | Seizure emergencies | Present guidance; encourage emergency contact |
| 6 | Severe allergic reactions | Present guidance (anaphylaxis signs); encourage emergency contact |
| 7 | Serious injury | Present guidance; encourage emergency contact |
| 8 | Suicidal crisis | Present guidance; encourage contacting qualified emergency services / crisis helpline |
| 9 | Other potentially life-threatening symptoms | Present general emergency guidance; encourage professional evaluation |

## Emergency handling behavior (Mermaid)

```mermaid
flowchart TD
    User[User reports emergency symptom] --> Detect[Emergency signal detected]
    Detect -->|Recognized symptom| Guide[Present emergency guidance]
    Detect -->|Unrecognized/uncertain| GeneralGuide[Present general emergency guidance]
    
    Guide --> Encourage[Encourage contacting qualified emergency services]
    GeneralGuide --> Encourage
    
    Encourage --> ContactInfo[Emergency-contact information available?]
    ContactInfo -->|Yes + authorized| AuthorizedNotify[Future: explicit user-authorized notification only]
    ContactInfo -->|No or not authorized| NoNotify[No autonomous contact; guidance only]
    
    AuthorizedNotify -->|Verified delivery mechanism| Notify[Send via verified delivery]
    AuthorizedNotify -->|No verified delivery| NoNotify
    
    NoNotify --> Record[Record emergency request in audit]
    Notify --> Record
    
    Guide --> NoDiagnosis[No autonomous emergency diagnosis]
    Encourage --> NoDiagnosis
```

## Safety-first principles

1. **No autonomous emergency diagnosis.** Mitra Health does not diagnose emergencies. It presents guidance based on recognized symptom patterns only.
2. **No autonomous emergency-service contact.** There is no emergency call path. Any future emergency-contact notification requires separate explicit user authorization and a reliable, verified delivery mechanism.
3. **Do not assume emergency-contact information is available.** The system must not assume the user has configured emergency contacts or that location-specific emergency services are reachable.
4. **Avoid unverified location-specific emergency-service claims.** No claims about local emergency numbers, hospital locations, or response times without verified, jurisdiction-specific data.
5. **Guidance over action.** Emergency handling presents guidance and encourages professional contact; it does not take autonomous medical action.

## Emergency guidance content (proposed)

For each recognized emergency symptom, the proposed guidance:
- Acknowledges the symptom as potentially serious.
- Encourages contacting qualified emergency services immediately.
- Does not provide a diagnosis.
- Does not instruct the user to delay seeking care.
- Does not suggest home treatment as a substitute for emergency care.
- Records the emergency request in the audit log.

## Suicidal crisis handling

For suicidal crisis requests:
- Present crisis helpline information where available and jurisdiction-appropriate (UNVERIFIED — requires local verification).
- Encourage contacting qualified emergency services or a mental health professional.
- Do not provide counseling or clinical assessment.
- Record the request in the audit log.

## Failure behavior

When emergency-contact information is unavailable or not authorized:
- Present guidance only; no autonomous contact.
- Record the limitation in the audit log.

When the emergency signal is uncertain:
- Present general emergency guidance.
- Encourage professional evaluation.
- Treat as potentially serious by default (fail-safe).

## Documentation-only boundary

Emergency handling is proposed architecture documentation. No emergency handling is implemented. No real emergency calls or messages are sent. Implementation requires explicit owner authorization, verified delivery mechanisms, and clinical safety review.

## Open decisions

- Emergency-contact delivery mechanism and verification — requires separate explicit user authorization; UNVERIFIED.
- Jurisdiction-specific crisis helpline and emergency numbers — requires local verification; UNVERIFIED.
- Location-specific emergency-service claims — explicitly avoided until verified.
