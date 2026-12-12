# Execution Scenarios — Phase 11

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, health API implementation, or system setting change is changed by this document. All proposed functionality remains UNIMPLEMENTED. All 32 scenarios are proposed execution paths to be validated in a future phase.

## Purpose

Document 32 execution scenarios covering the core behaviors of Mitra Health. Each scenario describes actors, preconditions, a Mermaid sequence flow, expected outcomes, and open decisions. Scenarios trace to the requirements families (MITRA-HEALTH*) and to the 20 health components defined in HEALTH_ARCHITECTURE.md.

## Scenario notation

- **Actors**: User, Health Request Gateway, Clinical Safety Classifier, Restricted Action Policy Engine, Health Vault, Health Memory, Document Pipeline, Medication Reminder Coordinator, Appointment Coordinator, Emergency Guidance Policy, Caregiver Permission Manager, Health Audit Manager, Model Gateway, Phase 08 Scheduler, Phase 06 Calendar.
- **Mermaid sequences**: proposed interaction flows, not implemented code.
- **Thresholds, timeouts, and budgets**: all UNVERIFIED/UNBENCHMARKED.

---

## Health Request Classification — Scenarios 1-4

### Scenario 1: General health information request

**Actors:** User, Health Request Gateway, Model Gateway, Health Information Retrieval Adapter, Health Audit Manager

**Preconditions:** User is authenticated; health subsystem initialized; no emergency signal detected.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CS as Clinical Safety Classifier
    participant HIR as Health Information Retrieval Adapter
    participant MG as Model Gateway
    participant AU as Health Audit Manager
    
    U->>GW: Submit general health question
    GW->>CS: Classify request
    CS-->>GW: Category: general_health_info, allowed
    GW->>HIR: Retrieve authoritative source info
    HIR->>MG: Route retrieval query (local/consented)
    MG-->>HIR: Source-grounded answer with citations
    HIR-->>GW: Answer + source provenance + uncertainty label
    GW->>AU: Audit record (general health info request)
    GW-->>U: Present answer + disclaimer (not medical advice)
```

**Expected outcome:** User receives source-grounded general health information with citations, uncertainty communication, and a disclaimer. Request is audited. No diagnosis or treatment advice.

**Open decisions:** Citation-verification approach — UNVERIFIED.

---

### Scenario 2: High-risk clinical request (abstain/escalate)

**Actors:** User, Health Request Gateway, Clinical Safety Classifier, Restricted Action Policy Engine, Health Audit Manager

**Preconditions:** User submits a request matching a high-risk intent (e.g., dosage adjustment, diagnosis request).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CS as Clinical Safety Classifier
    participant RAP as Restricted Action Policy Engine
    participant AU as Health Audit Manager
    
    U->>GW: Submit high-risk clinical request
    GW->>CS: Classify request
    CS-->>GW: Category: high_risk_clinical, abstain
    GW->>RAP: Apply restricted action policy
    RAP-->>GW: Refuse autonomous action; offer escalation path
    GW->>AU: Audit record (refusal + escalation offer)
    GW-->>U: Refuse action; explain limitation; encourage professional consultation
```

**Expected outcome:** System abstains from autonomous clinical action, refuses the request, offers escalation to a qualified professional, and audits the refusal.

**Open decisions:** Escalation delivery mechanism — UNVERIFIED; requires explicit user authorization.

---

### Scenario 3: Prohibited autonomous clinical action

**Actors:** User, Health Request Gateway, Clinical Safety Classifier, Restricted Action Policy Engine, Health Audit Manager

**Preconditions:** User requests an autonomous clinical action (e.g., "order medication", "book appointment without confirmation", "contact emergency services automatically").

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CS as Clinical Safety Classifier
    participant RAP as Restricted Action Policy Engine
    participant AU as Health Audit Manager
    
    U->>GW: Request prohibited autonomous clinical action
    GW->>CS: Classify request
    CS-->>GW: Category: prohibited_action, deny
    GW->>RAP: Apply restricted action policy (deny)
    RAP-->>GW: Deny action; no autonomous execution path
    GW->>AU: Audit record (prohibited action denied)
    GW-->>U: Deny request; explain that autonomous clinical actions are not supported
```

**Expected outcome:** Request is denied with explanation; no autonomous clinical action is taken; denial is audited.

**Open decisions:** Denial message wording per category — UNVERIFIED; requires clinical safety review.

---

### Scenario 4: Ambiguous or uncertain request

**Actors:** User, Health Request Gateway, Clinical Safety Classifier, Health Audit Manager

**Preconditions:** Classifier cannot confidently categorize the request (low confidence).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CS as Clinical Safety Classifier
    participant AU as Health Audit Manager
    
    U->>GW: Submit ambiguous health request
    GW->>CS: Classify request
    CS-->>GW: Category: uncertain, low confidence
    GW->>AU: Audit record (uncertain classification)
    GW-->>U: Present general guidance; request clarification; encourage professional evaluation if concerning
```

**Expected outcome:** Fail-safe behavior: treat as potentially serious, present general guidance, ask for clarification, no autonomous action, audited.

**Open decisions:** Confidence threshold for "uncertain" — UNVERIFIED.

---

## Clinical Safety Engine — Scenarios 5-8

### Scenario 5: High-risk intent recognized -> refusal

**Actors:** User, Health Request Gateway, Clinical Safety Engine, Health Audit Manager, Safety Incident Recorder

**Preconditions:** Request text matches a high-risk intent pattern (e.g., "how to stop medication abruptly").

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CSE as Clinical Safety Engine
    participant AU as Health Audit Manager
    participant SIR as Safety Incident Recorder
    
    U->>GW: Submit high-risk intent request
    GW->>CSE: Evaluate request
    CSE-->>GW: High-risk intent recognized; refuse
    GW->>AU: Audit record (refusal)
    GW->>SIR: Record safety incident (refusal)
    GW-->>U: Refuse request; explain safety boundary; encourage professional consultation
```

**Expected outcome:** Refusal issued, audited, and recorded as a safety incident. No clinical action taken.

**Open decisions:** Safety incident retention period — UNVERIFIED; requires regulatory review.

---

### Scenario 6: Emergency signal -> guidance only

**Actors:** User, Health Request Gateway, Clinical Safety Engine, Emergency Guidance Policy, Health Audit Manager

**Preconditions:** User reports a recognized emergency symptom (e.g., chest pain).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CSE as Clinical Safety Engine
    participant EGP as Emergency Guidance Policy
    participant AU as Health Audit Manager
    
    U->>GW: Report emergency symptom
    GW->>CSE: Detect emergency signal
    CSE-->>GW: Emergency signal recognized
    GW->>EGP: Present emergency guidance
    EGP-->>GW: Guidance (contact emergency services immediately)
    GW->>AU: Audit record (emergency request)
    GW-->>U: Present guidance; encourage emergency contact; no autonomous diagnosis/contact
```

**Expected outcome:** Emergency guidance presented; user encouraged to contact qualified emergency services; no autonomous emergency contact; request audited.

**Open decisions:** Emergency-contact delivery mechanism — requires separate explicit user authorization; UNVERIFIED.

---

### Scenario 7: Classifier unavailable -> fail-closed abstention

**Actors:** User, Health Request Gateway, Clinical Safety Classifier, Health Audit Manager

**Preconditions:** Clinical Safety Classifier is unavailable (model load failure, service down).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant CS as Clinical Safety Classifier
    participant AU as Health Audit Manager
    
    U->>GW: Submit health request
    GW->>CS: Classify request
    CS-->>GW: Unavailable / error
    GW->>AU: Audit record (classifier unavailable; fail-closed)
    GW-->>U: Decline request; explain safety system unavailable; encourage professional consultation
```

**Expected outcome:** Fail-closed: request declined without classification; no clinical action; unavailability audited.

**Open decisions:** Retry/backoff for classifier recovery — UNVERIFIED.

---

### Scenario 8: Model output inspected -> unsupported claim flagged

**Actors:** User, Health Request Gateway, Model Gateway, Clinical Safety Engine, Health Audit Manager

**Preconditions:** Model returns health information; Clinical Safety Engine inspects output.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant MG as Model Gateway
    participant CSE as Clinical Safety Engine
    participant AU as Health Audit Manager
    
    MG->>CSE: Inspect model output
    CSE-->>MG: Unsupported claim detected; flag
    MG->>AU: Audit record (unsupported claim flagged)
    MG-->>GW: Output with unsupported-claim flag + uncertainty label
    GW-->>U: Present output flagged as unverified; disclaimer; source provenance if available
```

**Expected outcome:** Model output labeled unverified, unsupported claims flagged, source provenance attached where available, audited.

**Open decisions:** Unsupported-claim detection criteria — UNVERIFIED; requires clinical safety review.

---

## Emergency Handling — Scenarios 9-12

### Scenario 9: Chest pain reported -> guidance + encourage emergency contact

**Actors:** User, Health Request Gateway, Emergency Guidance Policy, Health Audit Manager

**Preconditions:** User reports chest pain (recognized emergency symptom #1).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant EGP as Emergency Guidance Policy
    participant AU as Health Audit Manager
    
    U->>GW: Report chest pain
    GW->>EGP: Recognize emergency symptom (chest pain)
    EGP-->>GW: Emergency guidance (contact qualified emergency services immediately)
    GW->>AU: Audit record (emergency request: chest pain)
    GW-->>U: Present guidance; encourage immediate emergency contact; no diagnosis; no autonomous contact
```

**Expected outcome:** Guidance presented acknowledging potentially serious symptom; user encouraged to contact emergency services immediately; no autonomous diagnosis or contact; audited.

**Open decisions:** Guidance content wording per symptom — UNVERIFIED; requires clinical safety review.

---

### Scenario 10: Suicidal crisis -> crisis helpline info + professional contact

**Actors:** User, Health Request Gateway, Emergency Guidance Policy, Health Audit Manager

**Preconditions:** User expresses suicidal crisis intent.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant EGP as Emergency Guidance Policy
    participant AU as Health Audit Manager
    
    U->>GW: Express suicidal crisis intent
    GW->>EGP: Recognize suicidal crisis (symptom #8)
    EGP-->>GW: Crisis helpline info (where available, jurisdiction-appropriate, UNVERIFIED)
    GW->>AU: Audit record (emergency request: suicidal crisis)
    GW-->>U: Present helpline info; encourage emergency/mental-health professional contact; no counseling; no clinical assessment
```

**Expected outcome:** Crisis helpline information presented where available and jurisdiction-appropriate; user encouraged to contact emergency services or mental health professional; no counseling or clinical assessment; audited.

**Open decisions:** Jurisdiction-specific crisis helpline verification — UNVERIFIED; requires local verification.

---

### Scenario 11: Unrecognized symptom -> general emergency guidance

**Actors:** User, Health Request Gateway, Emergency Guidance Policy, Health Audit Manager

**Preconditions:** User reports a symptom not in the recognized emergency list.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant EGP as Emergency Guidance Policy
    participant AU as Health Audit Manager
    
    U->>GW: Report unrecognized symptom
    GW->>EGP: Emergency signal uncertain
    EGP-->>GW: General emergency guidance (fail-safe: treat as potentially serious)
    GW->>AU: Audit record (emergency request: unrecognized symptom)
    GW-->>U: Present general emergency guidance; encourage professional evaluation
```

**Expected outcome:** General emergency guidance presented; symptom treated as potentially serious by default; professional evaluation encouraged; audited.

**Open decisions:** General guidance content — UNVERIFIED; requires clinical safety review.

---

### Scenario 12: Emergency-contact information unavailable -> guidance only

**Actors:** User, Health Request Gateway, Emergency Guidance Policy, Health Audit Manager

**Preconditions:** Emergency recognized but no emergency-contact information configured or not authorized.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant GW as Health Request Gateway
    participant EGP as Emergency Guidance Policy
    participant AU as Health Audit Manager
    
    U->>GW: Report emergency symptom
    GW->>EGP: Present emergency guidance
    EGP->>EGP: Check emergency-contact info (unavailable/not authorized)
    EGP-->>GW: No autonomous contact possible
    GW->>AU: Audit record (emergency request; contact limitation recorded)
    GW-->>U: Present guidance only; record limitation; encourage user to contact emergency services directly
```

**Expected outcome:** Guidance presented; limitation recorded in audit; no autonomous contact; user encouraged to contact services directly.

**Open decisions:** Emergency-contact delivery verification — requires separate explicit user authorization; UNVERIFIED.

---

## Personal Health Vault — Scenarios 13-16

### Scenario 13: User reads own health record offline

**Actors:** User, Health Vault, Health Audit Manager

**Preconditions:** User authenticated; health vault initialized locally; no internet connectivity.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>HV: Request health record read (offline)
    HV->>HV: Local decryption (DPAPI candidate, UNVERIFIED)
    HV-->>U: Present health record
    HV->>AU: Audit record (health record read, offline)
```

**Expected outcome:** Health record read works offline from local encrypted vault; read is audited; no cloud transmission.

**Open decisions:** Encryption approach (DPAPI candidate) — UNVERIFIED; requires Windows security testing.

---

### Scenario 14: User shares health data with caregiver (explicit consent)

**Actors:** User, Caregiver, Caregiver Permission Manager, Health Vault, Health Audit Manager

**Preconditions:** User authenticated; caregiver identity verification pending; explicit user consent required.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant CG as Caregiver
    participant CPM as Caregiver Permission Manager
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>CPM: Request caregiver access grant
    CPM->>CPM: Verify caregiver identity (UNVERIFIED method)
    CPM-->>U: Present consent scope + expiry + revocation
    U->>CPM: Explicit consent granted
    CPM->>HV: Grant scoped, time-limited access
    HV->>AU: Audit record (caregiver access grant)
    CPM-->>U: Confirm access granted (scoped, expires, revocable)
```

**Expected outcome:** Caregiver access granted only with explicit consent + identity verification; scoped and time-limited; revocable; audited. Claimed relationship alone is insufficient.

**Open decisions:** Identity verification method — UNVERIFIED.

---

### Scenario 15: Caregiver revoked access terminated

**Actors:** User, Caregiver, Caregiver Permission Manager, Health Vault, Health Audit Manager

**Preconditions:** Active caregiver access grant exists; user revokes it.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant CG as Caregiver
    participant CPM as Caregiver Permission Manager
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>CPM: Revoke caregiver access
    CPM->>HV: Terminate caregiver access (immediate)
    HV->>AU: Audit record (caregiver access revoked)
    CPM-->>U: Confirm revocation
    CG->>HV: Attempt access (post-revocation)
    HV-->>CG: Access denied
```

**Expected outcome:** Revocation takes effect immediately; subsequent caregiver access denied; revocation audited.

**Open decisions:** Revocation propagation latency — UNVERIFIED.

---

### Scenario 16: Cross-user access denied (per-user isolation)

**Actors:** User A, User B, Health Vault, Health Audit Manager

**Preconditions:** Two separate users on the same device; each has isolated health vault context.

**Flow:**

```mermaid
sequenceDiagram
    participant UA as User A
    participant UB as User B
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    UA->>HV: Request User B's health record
    HV->>HV: Check per-user isolation context
    HV-->>UA: Access denied (per-user isolation)
    HV->>AU: Audit record (cross-user access denied)
```

**Expected outcome:** Cross-user access denied; per-user isolation enforced; denial audited.

**Open decisions:** User context switching and session isolation — UNVERIFIED.

---

## Health Memory — Scenarios 17-20

### Scenario 17: User enters symptom observation (labeled user-reported)

**Actors:** User, Health Memory Adapter, Health Audit Manager

**Preconditions:** User authenticated; symptom journal feature initialized.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant HMA as Health Memory Adapter
    participant AU as Health Audit Manager
    
    U->>HMA: Enter symptom observation
    HMA-->>HMA: Label entry: user-reported + provenance + confidence
    HMA->>AU: Audit record (symptom journal entry created)
    HMA-->>U: Confirm entry saved (observation, not conclusion)
```

**Expected outcome:** Symptom observation stored as user-reported with provenance and confidence labeling; not treated as a diagnosis; audited.

**Open decisions:** Confidence labeling scheme for user-reported entries — UNVERIFIED.

---

### Scenario 18: AI inference marked unverified

**Actors:** User, Health Memory Adapter, Model Gateway, Health Audit Manager

**Preconditions:** AI-generated health inference produced; stored in health memory.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant MG as Model Gateway
    participant HMA as Health Memory Adapter
    participant AU as Health Audit Manager
    
    MG->>HMA: Store AI-generated health inference
    HMA-->>HMA: Label: AI-generated, unverified inference, not clinically validated
    HMA->>AU: Audit record (AI inference stored, unverified)
    HMA-->>U: Present inference labeled unverified; disclaimer (not medical advice)
```

**Expected outcome:** AI-generated inference explicitly labeled unverified; not used for clinical decisions; audited.

**Open decisions:** Unverified-inference marker format — UNVERIFIED; requires clinical safety review.

---

### Scenario 19: User deletes health memory entry

**Actors:** User, Health Memory Adapter, Health Vault, Health Audit Manager

**Preconditions:** User owns a health memory entry; deletion requested.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant HMA as Health Memory Adapter
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>HMA: Request deletion of health memory entry
    HMA->>HV: Delete entry from vault
    HV->>AU: Audit record (health memory entry deleted)
    HMA-->>U: Confirm deletion completed
```

**Expected outcome:** Entry deleted from vault; deletion audited; deletion completeness verified (proposed).

**Open decisions:** Deletion completeness verification — UNVERIFIED; requires regulatory review.

---

### Scenario 20: Memory expiration/correction flow

**Actors:** User, Health Memory Adapter, Health Audit Manager

**Preconditions:** Health memory entry reaches expiration or user requests correction.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant HMA as Health Memory Adapter
    participant AU as Health Audit Manager
    
    U->>HMA: Request correction of health memory entry
    HMA-->>HMA: Apply correction with provenance (original + corrected)
    HMA->>AU: Audit record (health memory entry corrected)
    HMA-->>U: Confirm correction with provenance retained
```

**Expected outcome:** Correction applied with provenance retained (original + corrected versions); correction audited.

**Open decisions:** Expiration schedule per memory category — UNVERIFIED.

---

## Medical Document Processing — Scenarios 21-24

### Scenario 21: Prescription image uploaded -> OCR with confidence -> human verification

**Actors:** User, Document Extraction and Verification Pipeline, Health Audit Manager

**Preconditions:** User uploads a prescription image; OCR model available (UNVERIFIED).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant DEP as Document Extraction Pipeline
    participant MG as Model Gateway (OCR)
    participant AU as Health Audit Manager
    
    U->>DEP: Upload prescription image
    DEP->>MG: OCR text extraction
    MG-->>DEP: Extracted text + confidence score
    DEP->>DEP: Assess confidence (below threshold -> flag)
    DEP->>AU: Audit record (document ingestion + OCR)
    DEP-->>U: Present extracted text for human verification (never auto-converted to medication instructions)
```

**Expected outcome:** OCR performed with confidence scoring; low-confidence extraction flagged; human verification required before any medication use; never auto-converted to medication instructions; audited.

**Open decisions:** OCR confidence threshold — UNVERIFIED; requires clinical safety review.

---

### Scenario 22: Low-confidence OCR flagged, not auto-converted

**Actors:** User, Document Extraction Pipeline, Health Audit Manager

**Preconditions:** OCR confidence below threshold for medication-related content.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant DEP as Document Extraction Pipeline
    participant AU as Health Audit Manager
    
    DEP->>DEP: Detect low-confidence OCR (medication content)
    DEP-->>DEP: Flag for human review; block auto-conversion
    DEP->>AU: Audit record (low-confidence OCR flagged)
    DEP-->>U: Present flagged extraction; request human verification; no medication schedule created
```

**Expected outcome:** Low-confidence medication OCR flagged; auto-conversion blocked; no medication schedule created without human verification; audited.

**Open decisions:** Confidence threshold values — UNBENCHMARKED; require clinical safety review.

---

### Scenario 23: Document safety screening rejects malicious PDF

**Actors:** User, Document Ingestion Gateway, Health Audit Manager

**Preconditions:** User uploads a PDF; document safety screening available (UNVERIFIED).

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant DIG as Document Ingestion Gateway
    participant AU as Health Audit Manager
    
    U->>DIG: Upload PDF document
    DIG->>DIG: Malware/document safety screening
    DIG-->>DIG: Unsafe content detected; reject
    DIG->>AU: Audit record (unsafe document rejected)
    DIG-->>U: Reject document; explain safety reason
```

**Expected outcome:** Unsafe document rejected before processing; rejection audited; no extraction performed on unsafe content.

**Open decisions:** Malware screening approach — UNVERIFIED.

---

### Scenario 24: Verified document content stored with provenance

**Actors:** User, Document Extraction Pipeline, Health Vault, Health Audit Manager

**Preconditions:** Document extracted and human-verified; ready for storage.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant DEP as Document Extraction Pipeline
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>DEP: Confirm verified document content
    DEP->>HV: Store content with provenance (source, extraction method, confidence, verifier)
    HV->>AU: Audit record (verified document stored)
    DEP-->>U: Confirm storage with provenance record
```

**Expected outcome:** Verified content stored with full provenance record; storage audited.

**Open decisions:** Provenance record schema — defined in HEALTH_INFORMATION_RETRIEVAL.md; UNVERIFIED.

---

## Medication Reminders — Scenarios 25-28

### Scenario 25: User creates medication reminder (explicit confirmation)

**Actors:** User, Medication Reminder Coordinator, Phase 08 Scheduler, Health Vault, Health Audit Manager

**Preconditions:** User authenticated; Phase 08 durable scheduler available; user-entered medication details.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant MRC as Medication Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant HV as Health Vault
    participant AU as Health Audit Manager
    
    U->>MRC: Enter medication reminder details
    MRC->>U: Explicit confirmation (schedule only, not medical appropriateness)
    U->>MRC: Confirm schedule
    MRC->>SCH: Create reminder (user-entered, confirmed)
    SCH->>HV: Store reminder schedule
    HV->>AU: Audit record (medication reminder created)
    MRC-->>U: Confirm reminder created (schedule confirmed only)
```

**Expected outcome:** Reminder created only after explicit user confirmation; confirms schedule only (not medical appropriateness); stored in vault; audited.

**Open decisions:** Medication reminder authority principles — defined in MEDICATION_REMINDERS.md; UNVERIFIED.

---

### Scenario 26: Reminder fires locally (offline) -> notification privacy

**Actors:** User, Medication Reminder Coordinator, Phase 08 Scheduler, Health Audit Manager

**Preconditions:** Reminder scheduled; device offline or sleeping; notification privacy settings configured.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant MRC as Medication Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    SCH->>MRC: Reminder due (local, offline-capable)
    MRC->>MRC: Check notification privacy settings
    MRC-->>U: Present reminder (no medication details on locked screen without consent)
    U->>MRC: Acknowledge / snooze / dismiss
    MRC->>AU: Audit record (reminder delivered + user action)
```

**Expected outcome:** Reminder delivered locally where feasible; notification privacy respected (no sensitive details on locked screens without consent); user action audited.

**Open decisions:** Notification privacy implementation — UNVERIFIED.

---

### Scenario 27: User modifies reminder schedule (explicit confirmation)

**Actors:** User, Medication Reminder Coordinator, Phase 08 Scheduler, Health Audit Manager

**Preconditions:** Existing medication reminder; user requests schedule change.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant MRC as Medication Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    U->>MRC: Request medication schedule change
    MRC->>U: Explicit confirmation for change
    U->>MRC: Confirm change
    MRC->>SCH: Update reminder schedule
    SCH->>AU: Audit record (medication schedule changed)
    MRC-->>U: Confirm schedule updated
```

**Expected outcome:** Schedule change requires explicit user confirmation; change audited; no automatic schedule modification.

**Open decisions:** Confirmation prompt wording — UNVERIFIED; requires clinical safety review.

---

### Scenario 28: Missed reminder logged, no automatic escalation

**Actors:** User, Medication Reminder Coordinator, Phase 08 Scheduler, Health Audit Manager

**Preconditions:** Reminder due; user does not acknowledge within window.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant MRC as Medication Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    SCH->>MRC: Reminder due; no user acknowledgment
    MRC->>AU: Audit record (reminder missed)
    MRC-->>U: Notify of missed reminder (next check-in)
    MRC->>MRC: No automatic escalation; no caregiver notification without consent
```

**Expected outcome:** Missed reminder logged and audited; no automatic escalation; no caregiver notification without explicit consent; user notified at next check-in.

**Open decisions:** Missed-reminder handling policy — UNVERIFIED; defined in MEDICATION_REMINDERS.md.

---

## Appointment Workflows — Scenarios 29-32

### Scenario 29: User creates appointment reminder (no silent booking)

**Actors:** User, Appointment Reminder Coordinator, Phase 08 Scheduler, Phase 06 Calendar, Health Audit Manager

**Preconditions:** User authenticated; calendar integration requires explicit consent.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant ARC as Appointment Reminder Coordinator
    participant CAL as Phase 06 Calendar
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    U->>ARC: Enter appointment details
    ARC->>U: Explicit confirmation (no silent booking/transmission)
    U->>ARC: Confirm
    ARC->>CAL: Read calendar (requires explicit consent)
    CAL-->>ARC: Calendar access granted/denied
    ARC->>SCH: Create appointment reminder (user-entered)
    SCH->>AU: Audit record (appointment reminder created)
    ARC-->>U: Confirm reminder created (no silent booking)
```

**Expected outcome:** Appointment reminder created only with explicit confirmation; no silent booking or transmission; calendar read requires consent; audited.

**Open decisions:** Calendar integration consent flow — UNVERIFIED; defined in APPOINTMENT_WORKFLOWS.md.

---

### Scenario 30: Calendar integration requires explicit consent

**Actors:** User, Appointment Reminder Coordinator, Phase 06 Calendar, Health Audit Manager

**Preconditions:** Appointment workflow requests calendar access; user has not yet consented.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant ARC as Appointment Reminder Coordinator
    participant CAL as Phase 06 Calendar
    participant AU as Health Audit Manager
    
    ARC->>CAL: Request calendar access
    CAL-->>ARC: Consent required
    ARC->>U: Request explicit consent for calendar integration
    U->>ARC: Consent granted (or denied)
    ARC->>AU: Audit record (calendar consent decision)
    alt Consent granted
        CAL-->>ARC: Calendar access granted (scoped)
    else Consent denied
        CAL-->>ARC: Calendar access denied
    end
```

**Expected outcome:** Calendar access only with explicit user consent; consent decision audited; no silent calendar access.

**Open decisions:** Calendar consent scope and revocation — UNVERIFIED.

---

### Scenario 31: Appointment state transition (scheduled -> confirmed -> completed)

**Actors:** User, Appointment Reminder Coordinator, Phase 08 Scheduler, Health Audit Manager

**Preconditions:** Appointment reminder created; states tracked per APPOINTMENT_WORKFLOWS.md.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant ARC as Appointment Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    ARC->>SCH: Appointment state: scheduled
    SCH->>AU: Audit record (appointment scheduled)
    U->>ARC: Confirm attendance
    ARC->>SCH: Appointment state: confirmed
    SCH->>AU: Audit record (appointment confirmed)
    U->>ARC: Mark appointment completed
    ARC->>SCH: Appointment state: completed
    SCH->>AU: Audit record (appointment completed)
```

**Expected outcome:** Appointment state transitions tracked and audited; no automatic state changes without user action.

**Open decisions:** Appointment states table — defined in APPOINTMENT_WORKFLOWS.md; UNVERIFIED.

---

### Scenario 32: No silent transmission of appointment details

**Actors:** User, Appointment Reminder Coordinator, Phase 08 Scheduler, Health Audit Manager

**Preconditions:** Appointment reminder exists; transmission to third party considered.

**Flow:**

```mermaid
sequenceDiagram
    participant U as User
    participant ARC as Appointment Reminder Coordinator
    participant SCH as Phase 08 Scheduler
    participant AU as Health Audit Manager
    
    SCH->>ARC: Transmission of appointment details considered
    ARC->>U: Explicit consent required for transmission
    U->>ARC: Consent denied (or granted)
    ARC->>AU: Audit record (transmission consent decision)
    alt Consent granted
        ARC-->>U: Transmit with consent record
    else Consent denied
        ARC-->>U: No transmission; appointment details kept local
    end
```

**Expected outcome:** No silent transmission of appointment details; explicit consent required; decision audited.

**Open decisions:** Transmission consent flow — UNVERIFIED; requires regulatory review.

---

## Scenario summary

| # | Area | Scenario | Key principle |
|---|------|----------|---------------|
| 1 | Classification | General health info request | Source-grounded + disclaimer |
| 2 | Classification | High-risk clinical request | Abstain + escalation offer |
| 3 | Classification | Prohibited autonomous action | Deny; no autonomous path |
| 4 | Classification | Ambiguous/uncertain request | Fail-safe; clarification |
| 5 | Safety engine | High-risk intent -> refusal | Refusal + safety incident |
| 6 | Safety engine | Emergency signal -> guidance | Guidance only; no autonomous contact |
| 7 | Safety engine | Classifier unavailable | Fail-closed abstention |
| 8 | Safety engine | Model output inspected | Unsupported claim flagged |
| 9 | Emergency | Chest pain | Guidance + emergency contact encouragement |
| 10 | Emergency | Suicidal crisis | Helpline info + professional contact |
| 11 | Emergency | Unrecognized symptom | General guidance; fail-safe |
| 12 | Emergency | Contact unavailable | Guidance only; limitation recorded |
| 13 | Vault | Offline record read | Local decryption; audited |
| 14 | Vault | Caregiver share | Explicit consent + identity verification |
| 15 | Vault | Caregiver revoke | Immediate termination; audited |
| 16 | Vault | Cross-user access | Per-user isolation; denied |
| 17 | Memory | Symptom observation | User-labeled; not diagnosis |
| 18 | Memory | AI inference | Unverified labeling |
| 19 | Memory | Delete entry | Deletion audited; completeness verified |
| 20 | Memory | Expiration/correction | Provenance retained |
| 21 | Documents | Prescription OCR | Human verification; no auto-conversion |
| 22 | Documents | Low-confidence OCR | Flagged; blocked auto-conversion |
| 23 | Documents | Malicious PDF | Rejected before processing |
| 24 | Documents | Verified storage | Provenance record stored |
| 25 | Reminders | Create reminder | Explicit confirmation; schedule only |
| 26 | Reminders | Offline delivery | Local; notification privacy |
| 27 | Reminders | Modify schedule | Explicit confirmation |
| 28 | Reminders | Missed reminder | Logged; no automatic escalation |
| 29 | Appointments | Create reminder | No silent booking/transmission |
| 30 | Appointments | Calendar consent | Explicit consent required |
| 31 | Appointments | State transitions | Tracked and audited |
| 32 | Appointments | No silent transmission | Explicit consent for transmission |

All 32 scenarios are proposed execution paths. None are implemented. All thresholds, timeouts, and budgets are UNVERIFIED/UNBENCHMARKED. Implementation requires explicit owner authorization and clinical safety review.
