# Provider Architecture

**Status: PROPOSED; documentation only; no provider adapter implemented.**

## Purpose

Mitra OS must not depend on a single AI provider. The provider architecture defines how providers are abstracted, registered, selected, and made resilient, so that any provider can be added, removed, or replaced without changing the gateway or core runtime.

## Provider candidates (researched, UNVERIFIED claims marked)

All providers below are PLANNED candidates. Free-tier availability, rate limits, pricing, and terms are UNVERIFIED until confirmed against official documentation at integration time. No API key or endpoint is configured.

| Provider | Purpose | Auth method | Protocols | Model families | Streaming | Structured output | Tool calling | Multimodal | Context window | Free tier | Billing | Geo restrictions | Data retention | Research date | Verification |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Google Gemini | General model | API key (UNVERIFIED) | REST/gRPC (UNVERIFIED) | Gemini 1.5/2.0 (UNVERIFIED) | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Free tier exists for some models (UNVERIFIED limits) | Paid upgrade available | UNVERIFIED | UNVERIFIED | 2026-12-10 | PARTIAL |
| NVIDIA NIM | Hosted inference | API key (UNVERIFIED) | REST (UNVERIFIED) | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | 2026-12-10 | UNVERIFIED |
| OpenRouter | Model routing | API key | REST | 25+ free models, 4 free providers | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | Per-model guides | 50 requests/day (free models) | 5.5%/8% fee | EU/US in-region routing (paid plans) | UNVERIFIED | 2026-12-10 | PARTIAL |
| Groq | Inference | API key (UNVERIFIED) | REST (UNVERIFIED) | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | 2026-12-10 | UNVERIFIED |
| Cerebras | Inference | API key (UNVERIFIED) | REST (UNVERIFIED) | gpt-oss-120b, qwen-3.8-27b | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | 65k/131k (free/paid) gpt-oss; 64k/128k (free/paid) qwen | Free Trial and Pay as You Go tiers | UNVERIFIED | UNVERIFIED | UNVERIFIED | 2026-12-10 | PARTIAL |
| Hugging Face | Model hosting | API key (UNVERIFIED) | REST (UNVERIFIED) | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | 2026-12-10 | UNVERIFIED |
| MedGemma endpoint | Medical information | API key (UNVERIFIED) | REST (UNVERIFIED) | MedGemma 2 E4B, 26B MoE | UNVERIFIED | UNVERIFIED | UNVERIFIED | Imaging (26B MoE) | UNVERIFIED | Free hosted inference UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | 2026-12-10 | PARTIAL |
| Local inference | Optional CPU inference | none | offline | Quantized SLMs (UNVERIFIED) | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | UNVERIFIED | N/A (local) | none | none | Local by default | 2026-12-10 | UNVERIFIED |

## Research sources consulted

- Google AI Studio / Gemini pricing: https://aistudio.google.com/docs/pricing (partial fetch; rate limits, structured output, streaming, geographic restrictions, data retention unverified)
- OpenRouter free models: https://openrouter.ai/openrouter/free
- OpenRouter pricing: https://openrouter.ai/pricing
- Cerebras public models: https://inference-docs.cerebras.ai/models/overview (partial; rate limits, pricing, auth, geographic restrictions unverified)
- MedGemma: https://blog.google/innovation-and-ai/technology/health/medgemma-2/
- Provider registry: `../../../registry/providers.toml`

## Key research findings

- Free model weights do not imply free hosted inference.
- Free trial credits do not imply permanent free-tier access.
- OpenRouter free models are capped at approximately 50 requests/day; paid models use provider limits.
- Cerebras offers gpt-oss-120b (65k/131k context free/paid) and qwen-3.8-27b (64k/128k free/paid) on Free Trial and Pay as You Go tiers.
- MedGemma 2 E4B is designed for on-device deployment; 26B MoE supports server and local hosting with reasoning, summarization, imaging, and tool use.
- MedGemma hosted inference is available through Hugging Face, Ollama, and Google Cloud's Gemini platform; free hosted inference is unverified.

## Provider abstraction hierarchy

```mermaid
flowchart TB
    GW[AiGateway] --> Router[ModelRouter]
    GW --> Provider[AiProvider trait]
    Provider --> GEM[Gemini adapter]
    Provider --> NIM[NVIDIA NIM adapter]
    Provider --> OR[OpenRouter adapter]
    Provider --> GQ[Groq adapter]
    Provider --> CB[Cerebras adapter]
    Provider --> HF[Hugging Face adapter]
    Provider --> MG[MedGemma endpoint adapter]
    Provider --> LOC[Local inference adapter]
    Router --> Cap[Model capability registry]
    Cred[CredentialStore] --> Provider
    Quota[QuotaManager] --> Provider
    Health[Provider health] --> Provider
```

Each provider adapter advertises capabilities, context/output limits, streaming, auth, privacy, and a free-tier verification date. Unknown cost or quota means unavailable. The adapter depends inward on gateway contracts; core must not import provider implementations.

```rust
// Illustrative only.
pub trait AiProvider {
    fn descriptor(&self) -> ProviderDescriptor;
    async fn infer(&self, req: NormalizedRequest, cx: CancellationScope)
        -> Result<NormalizedResponse, ProviderError>;
    async fn health(&self) -> ProviderHealth;
}
```

## Unverified provider claims

The following could not be verified from official sources in this session and are explicitly marked UNVERIFIED:
- NVIDIA NIM: all capability fields.
- Groq: all capability fields.
- Hugging Face: all capability fields.
- Gemini: RPM/TPM, structured output, streaming, geographic restrictions, data retention.
- Cerebras: rate limits, pricing, authentication, geographic restrictions, data retention.
- MedGemma: streaming, structured output, tool calling, free hosted inference, data retention.
- Local inference: all capability fields and resource requirements.

## Related

- [MODEL_CAPABILITY_REGISTRY.md](MODEL_CAPABILITY_REGISTRY.md) — model-level capability independent of provider.
- [CREDENTIAL_MANAGEMENT.md](CREDENTIAL_MANAGEMENT.md) — provider credentials.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — free-tier enforcement per provider.
- [PROVIDER_RESILIENCE.md](PROVIDER_RESILIENCE.md) — health and failover.
- [AI_SECURITY.md](AI_SECURITY.md) — provider trust boundaries.
