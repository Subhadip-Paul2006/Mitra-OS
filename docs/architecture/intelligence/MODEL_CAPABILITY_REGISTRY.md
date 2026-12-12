# Model Capability Registry

**Status: PROPOSED; documentation only; no registry implemented.**

## Purpose

The model capability registry is independent of the provider registry. A single model family may be available through multiple providers with different capabilities, quotas, privacy policies, and latency. The registry describes models, not providers.

## Conceptual fields

| Field | Description |
|---|---|
| Model identifier | Stable ID within the registry. |
| Provider identifier | Provider offering this model (a model may appear under multiple providers). |
| Model family | Family name (e.g., Gemini, Qwen, MedGemma). |
| Model version | Version string; pinned per registration. |
| Availability status | Available / deprecated / unavailable / limited. |
| Task capabilities | General conversation, classification, coding, research, etc. |
| Context limits | Input context window in tokens. |
| Output limits | Max output tokens. |
| Supported modalities | Text, image, document, audio. |
| Structured output support | JSON schema enforcement yes/no/partial. |
| Tool-calling support | Yes/no/partial. |
| Reasoning support | Native reasoning tokens yes/no. |
| Streaming support | Yes/no. |
| Free-tier eligibility | Eligible for free tier under this provider. |
| Privacy classification | Public/internal/personal/sensitive/medical/credential/restricted. |
| Expected latency | Illustrative only; not measured. |
| Resource requirements | RAM/CPU/GPU for local models. |
| Verification timestamp | When capabilities were last verified. |
| Deprecation status | Deprecation date or none. |

## Capability comparison matrix (proposed, illustrative)

| Task | General conversation | Fast classification | Complex reasoning | Coding | Research synthesis | Document analysis | Image understanding | Embeddings | Medical information | Offline inference |
|---|---|---|---|---|---|---|---|---|---|---|
| Preferred model characteristics | Balanced, low latency | Small, fast, cheap | Large, high reasoning | Code-trained, structured output | Long context, synthesis | Long context, extraction | Vision-capable | Embedding model | MedGemma-compatible | Quantized SLM, CPU |
| Example providers | Gemini, OpenRouter | OpenRouter, Groq | Cerebras, Gemini | Gemini, OpenRouter | Gemini, Cerebras | Gemini, OpenRouter | MedGemma 26B MoE | Hugging Face | MedGemma | Local (llama.cpp/Candle/ONNX) |
| Free-tier eligibility | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | N/A (local) |
| Privacy classification | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Restricted | Local by default |

No permanent winning model is selected without supporting benchmarks. All capabilities above are illustrative and UNVERIFIED until confirmed against official provider documentation.

## Model capability taxonomy

```mermaid
flowchart TB
    Model[Model identifier] --> Family[Model family]
    Model --> Version[Model version]
    Family --> Caps[Task capabilities]
    Caps --> Conv[General conversation]
    Caps --> Class[Fast classification]
    Caps --> Reason[Complex reasoning]
    Caps --> Code[Coding]
    Caps --> Research[Research synthesis]
    Caps --> Doc[Document analysis]
    Caps --> Image[Image understanding]
    Caps --> Emb[Embeddings]
    Caps --> Medical[Medical information]
    Caps --> Offline[Offline inference]
    Model --> Ctx[Context limits]
    Model --> Out[Output limits]
    Model --> Mod[Supported modalities]
    Model --> Struct[Structured output support]
    Model --> Tool[Tool-calling support]
    Model --> Reasoning[Reasoning support]
    Model --> Stream[Streaming support]
    Model --> FreeTier[Free-tier eligibility]
    Model --> Privacy[Privacy classification]
    Model --> Latency[Expected latency]
    Model --> Resources[Resource requirements]
    Model --> Verified[Verification timestamp]
    Model --> Deprecated[Deprecation status]
```

## Model registration lifecycle

```mermaid
flowchart LR
    Discovered[Model discovered] --> Survey[Capability survey]
    Survey --> Register[Registry registration]
    Register --> Discovery[Capability discovery]
    Discovery --> Eligible[Routing eligibility]
    Eligible --> Deprecation[Deprecation review]
    Deprecation -->|deprecated| Retired[Removed from routing]
```

## Capability discovery workflow

1. Provider advertises models and capabilities.
2. Gateway surveys capabilities against the registry schema.
3. Unverified fields are marked UNVERIFIED; the model is not eligible for routing until verified.
4. Verified models enter routing candidates; unverified models fail closed.
5. Deprecation review moves models to deprecated status; routing stops selecting them.

## Related

- [PROVIDER_ARCHITECTURE.md](PROVIDER_ARCHITECTURE.md) — provider registry and candidates.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — uses capability registry for candidate scoring.
- [AI_SECURITY.md](AI_SECURITY.md) — privacy classification feeds provider eligibility.
