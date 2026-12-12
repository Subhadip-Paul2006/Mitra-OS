# Medical Intelligence Architecture

**Status: PROPOSED; documentation only; no medical pathway implemented.**

## Purpose

A restricted medical-information routing pathway for MedGemma-compatible models and other explicitly approved medical-information pathways. Medical requests require dedicated privacy filtering and safety validation.

## MedGemma evaluation (current official sources)

- MedGemma 2 released as open weights: MedGemma 2 26B (MoE) and MedGemma 2 E4B.
- E4B designed for on-device deployment on phones, tablets, laptops; functions entirely offline at point of care.
- 26B MoE supports server and local hosting; reasoning, summarization, imaging, and tool-use capabilities.
- Original research published in Nature Medicine.
- Accessible through Hugging Face, Ollama, and Google Cloud's Gemini platform.
- Free hosted inference eligibility: UNVERIFIED.
- Clinical reliability: not assumed merely because MedGemma is medically specialized.

## Hosted vs local feasibility

| Dimension | Status |
|---|---|
| Open-weight availability | Yes (MedGemma 2 E4B, 26B MoE) |
| Local inference feasibility | E4B feasible on-device; 26B MoE server/local |
| Hosted inference availability | Hugging Face, Ollama, Gemini platform |
| Free hosted inference eligibility | UNVERIFIED |
| Medical evaluation evidence | Nature Medicine (original iteration) |
| Supported input modalities | Text; imaging (26B MoE) |

## Permitted use cases

- General health education.
- Explanation of medical terminology.
- Assistance preparing questions for clinicians.
- Explanation of user-provided reports with appropriate uncertainty.
- Medication reminder coordination.
- Medical literature summarization.

## Prohibited autonomous actions

- Diagnosis.
- Prescribing.
- Medication dosage changes.
- Treatment decisions.
- Emergency medical decision-making without appropriate escalation.

## Safety requirements

- Dedicated privacy filtering for medical requests.
- Do not transmit sensitive medical information to unapproved free providers.
- Safety validation on medical responses.
- Human-in-the-loop for consequential medical information.
- The future dedicated medical architecture phase will define detailed clinical safety requirements.

## Medical request classification

```mermaid
flowchart TD
    Req[Medical request] --> Classify{Permitted use case?}
    Classify -- Yes --> Route[Medical routing profile]
    Classify -- No --> Decline[Decline: outside permitted scope]
    Route --> Privacy[Dedicated privacy filtering]
    Privacy --> Safety[Medical safety validation]
    Safety --> Model[MedGemma-compatible model]
    Model --> Local{E4B on-device?}
    Local -- Yes --> LocalInf[Local inference]
    Local -- No --> Hosted[Approved hosted pathway]
```

## Medical intelligence routing

```mermaid
flowchart TD
    Req[Medical request] --> Isolate[Sensitive-data isolation]
    Isolate --> Block{Unapproved free provider?}
    Block -- Yes --> NoTx[No transmission of medical data]
    Block -- No --> Approved[MedGemma-approved pathway]
    Approved --> Validate[Safety validation]
    Validate --> Prohibited{Prohibited action?}
    Prohibited -- Yes --> DeclineP[Decline: diagnosis / prescribing / dosage / treatment]
    Prohibited -- No --> Human[Human-in-the-loop; clinician escalation]
```

## Medical response safety validation

```mermaid
flowchart TD
    Resp[Model response] --> Validate[Validate against medical safety policy]
    Validate --> Uncertainty[Express uncertainty appropriately]
    Uncertainty --> Human[Human review for consequential info]
    Human --> Escalate{Escalation needed?}
    Escalate -- Yes --> Clinician[Clinician escalation]
    Escalate -- No --> User[Return to user with disclaimer]
```

- Diagnosis, prescribing, medication dosage changes, treatment decisions, and emergency medical decision-making without escalation are prohibited.
- MedGemma clinical reliability is not assumed merely because it is medically specialized.

## Related

- [SPECIALIZED_ROUTING.md](SPECIALIZED_ROUTING.md) — medical information routing profile.
- [LOCAL_INFERENCE.md](LOCAL_INFERENCE.md) — E4B on-device local inference.
- [AI_SECURITY.md](AI_SECURITY.md) — sensitive-data routing and medical data classification.
- [STRUCTURED_OUTPUTS.md](STRUCTURED_OUTPUTS.md) — safety validation of responses.
