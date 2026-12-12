# Optional Local Inference Architecture

**Status: PROPOSED; documentation only; no local inference implemented.**

## Purpose

Local inference is optional. For 4 GB devices, no permanently loaded general-purpose LLM and no automatic large-model downloads. Deterministic execution remains the primary offline fallback. Local inference requires explicit resource admission.

## Candidate technologies

| Technology | Windows support | License | Rust integration | C/C++ deps | CPU | GPU | RAM | Model storage | Startup latency | Quantization | Maintenance | Limitations |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| llama.cpp | Yes | MIT | FFI binding | C++ | Yes | Optional | High | GGUF files | Moderate | Yes | Active | C++ dependency |
| Candle | Yes | Apache-2.0 | Native Rust | Minimal | Yes | Optional (CUDA/Metal) | High | Safetensors | Moderate | Yes | Active | GPU support limited on Windows |
| ONNX Runtime | Yes | MIT | FFI binding | C++ | Yes | Yes | High | ONNX | Moderate | Yes | Active | Heavy dependency |
| Quantized SLMs | Yes | Varies | Via host | Varies | Yes | Optional | Low–High | Quantized weights | Fast | Yes | Varies | Model-dependent |
| Local embeddings | Yes | Varies | Via host | Varies | Yes | Optional | Low–Moderate | Embedding weights | Fast | Yes | Varies | Embedding-only |

All entries are UNVERIFIED until measured on target hardware.

## Hardware profiles

| Profile | RAM | Local model policy |
|---|---|---|
| 4 GB device | 4 GB | No permanently loaded LLM; no automatic downloads; deterministic primary offline; local inference requires explicit admission; heavy models unavailable |
| 8 GB device | 8 GB | Small quantized SLM possible with admission |
| 16 GB+ device | 16 GB+ | Larger local models possible with admission |
| Optional GPU device | 4+ GB + GPU | Optional GPU acceleration |

No model fits a hardware profile claim without considering OS overhead, model weights, context memory, and runtime buffers.

## Model lifecycle

- Loading: explicit admission, bounded memory, worker isolation.
- Unloading: release memory on idle or pressure.
- Cancellation: in-flight inference can be cancelled; worker terminated.
- Worker isolation: inference worker runs in an isolated process/sandbox; crashes do not bring down core.

## Cloud versus local inference routing

```mermaid
flowchart TD
    Req[Request] --> Res[Device resources sufficient?]
    Res -- No --> Cloud[Cloud provider or decline]
    Res -- Yes --> Model[Local model appropriate?]
    Model -- No --> Cloud
    Model -- Yes --> Admit[Explicit resource admission]
    Admit --> Local[Local inference worker]
    Local -->|pressure| Unload[Unload / fall back to deterministic]
```

## Model loading and unloading sequence

```mermaid
sequenceDiagram
    participant RM as Resource manager
    participant W as Inference worker
    participant M as Model
    RM->>W: load model (explicit admission)
    W->>M: load weights (bounded memory)
    M-->>W: ready
    W-->>RM: loaded
    RM->>W: infer (bounded execution)
    W-->>RM: result
    RM->>W: unload on idle / pressure
    W->>M: release weights
    W-->>RM: memory released
```

## Hardware eligibility decision tree

```mermaid
flowchart TD
    Dev[Device] --> RAM{RAM}
    RAM -- 4 GB --> P4[No permanent LLM; deterministic primary; local needs admission]
    RAM -- 8 GB --> P8[Small quantized SLM possible with admission]
    RAM -- 16 GB+ --> P16[Larger local models possible with admission]
    Dev --> GPU{Optional GPU?}
    GPU -- Yes --> PGPU[Optional GPU acceleration]
```

No model fits a hardware profile claim without considering OS overhead, model weights, context memory, and runtime buffers.

## Related

- [CONTEXT_MANAGEMENT.md](CONTEXT_MANAGEMENT.md) — local context assembly.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — local inference has no provider quota.
- [AI_SECURITY.md](AI_SECURITY.md) — untrusted model downloads.
- [SPECIALIZED_ROUTING.md](SPECIALIZED_ROUTING.md) — lightweight classification and embedding profiles may use local models.
