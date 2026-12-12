# Specialized Intelligence Routing

**Status: PROPOSED; documentation only; no routing profiles implemented.**

## Purpose

Routing profiles define how different request classes are handled. Profiles are configurable, not hardcoded, so the owner can adjust preferred models, eligible providers, context policy, privacy, output validation, fallback, and execution budget.

## Routing profiles

| Profile | Required capabilities | Preferred model characteristics | Eligible providers | Context policy | Privacy requirements | Output validation | Fallback policy | Max execution budget |
|---|---|---|---|---|---|---|---|---|
| General assistant | Conversation, summarization, rewriting | Balanced, low latency | Gemini, OpenRouter | Layers 0–3 | Personal OK with consent | Schema-optional | Next eligible provider | UNVERIFIED |
| Reasoning | Complex planning, math, technical analysis | High reasoning, large context | Cerebras, Gemini | Layers 0–4 | Personal OK | JSON schema | Decline if none | UNVERIFIED |
| Coding | Repo analysis, codegen, debugging, tool requests | Code-trained, structured output | Gemini, OpenRouter | Layers 0–3 + repo context | Personal OK, no secrets | Tool-call validation | Decline if none | UNVERIFIED |
| Research | Query planning, source comparison, synthesis | Long context, evidence synthesis | Gemini, Cerebras | Layers 0–5 | Personal OK | Citation validation | Decline if none | UNVERIFIED |
| Multimodal | Images, screenshots, documents | Vision-capable | MedGemma 26B MoE, Gemini | Layers 0–3 + media | Sensitive data filtered | Schema validation | Decline if none | UNVERIFIED |
| Medical information | MedGemma-compatible pathways | MedGemma E4B / 26B MoE | MedGemma endpoint (local preferred) | Layers 0–2 only | Restricted; no unapproved providers | Safety validation | Decline; never fall back to unapproved provider | UNVERIFIED |
| Lightweight classification | Intent detection, categorization, extraction | Small, fast | OpenRouter, local | Layers 0–1 | Personal OK | Schema validation | Local fallback | UNVERIFIED |
| Embedding and retrieval | Semantic retrieval, memory | Embedding model | Hugging Face, local | Layers 0–3 | Personal OK | Dimension check | Local only | UNVERIFIED |

All provider and budget entries are UNVERIFIED placeholders.

## Medical information profile (restricted)

- Permitted use cases: general health education, medical terminology explanation, help preparing questions for clinicians, explanation of user-provided reports with uncertainty, medication reminder coordination, medical literature summarization.
- Prohibited autonomous actions: diagnosis, prescribing, medication dosage changes, treatment decisions, emergency medical decision-making without escalation.
- Dedicated privacy filtering and safety validation required.
- Do not transmit sensitive medical information to unapproved free providers.
- MedGemma is open-weight; clinical reliability is not assumed merely because it is medically specialized.

## Model profiles are configurable

Profiles live in configuration, not source. Changing a profile must not require recompilation or gateway redesign.

## Medical intelligence routing (restricted profile)

```mermaid
flowchart TD
    MedReq[Medical request] --> Privacy[Dedicated privacy filtering]
    Privacy --> Safety[Medical safety validation]
    Safety --> Profile[Medical routing profile]
    Profile --> MedGemma[MedGemma-compatible model]
    MedGemma --> Local{E4B on-device feasible?}
    Local -- Yes --> LocalInf[Local inference]
    Local -- No --> Hosted[Approved hosted pathway]
    Hosted --> Unapproved{Unapproved free provider?}
    Unapproved -- Yes --> Block[Block transmission]
    Unapproved -- No --> HostedInf[Hosted inference]
    Safety --> Prohibited{Prohibited action?}
    Prohibited -- Yes --> Decline[Decline: diagnosis/prescribing/treatment]
    Prohibited -- No --> Human[Human-in-the-loop; clinician escalation]
```

## Related

## Related

- [MODEL_ROUTING.md](MODEL_ROUTING.md) — routing pipeline and filters.
- [MEDICAL_INTELLIGENCE.md](MEDICAL_INTELLIGENCE.md) — medical pathway details.
- [LOCAL_INFERENCE.md](LOCAL_INFERENCE.md) — offline/local profile options.
- [AI_SECURITY.md](AI_SECURITY.md) — data classification and provider eligibility.
