# End-to-End Execution Scenarios

**Status: PROPOSED; documentation only; no scenario implemented.**

## Purpose

Twelve end-to-end scenarios (A–L) document how the intelligence architecture behaves in representative situations. Each scenario is a proposed contract, not a test of implemented behavior.

## Scenario A — Deterministic command

User: "Open Notepad."
- Intent classification: deterministic command (registered command match).
- No AI inference occurs.
- Permission gate authorizes process launch.
- Mitra System launches Notepad within bounded execution.
- Mermaid sequence: scenario-a-deterministic-command

## Scenario B — Simple conversation

User: "What is the capital of France?"
- Intent: simple AI task.
- Lightweight eligible model (free tier, verified) handles it.
- Context layers 0–2; bounded tokens.
- Response validated; returned with provenance.
- Mermaid sequence: scenario-b-simple-conversation

## Scenario C — Complex coding task

User: "Refactor this function and add error handling."
- Intent: coding task.
- Coding-capable model receives targeted repository context (bounded).
- Bounded execution permissions; tool-call validation required.
- Permission gate authorizes any file mutation.
- Mermaid sequence: scenario-c-complex-coding

## Scenario D — Multi-source research

User: "Compare three sources on this topic and summarize."
- Different intelligence stages: planning, evidence synthesis, response validation.
- Research model routing; citation validation against retrieved sources.
- Mermaid sequence: scenario-d-multi-source-research

## Scenario E — Gemini quota exhausted

User asks a question; Gemini free quota is exhausted.
- Router evaluates other legitimate eligible providers (OpenRouter, Cerebras, etc.).
- Hard filters: free-tier eligibility, quota, privacy, provider health.
- Falls back to next eligible provider; never paid.
- Mermaid sequence: scenario-e-gemini-quota-exhausted

## Scenario F — All free providers unavailable

- Deterministic execution where applicable.
- Approved local inference if resources permit.
- Reduced-complexity mode where appropriate.
- Defer eligible non-urgent tasks with authorization.
- Notify user: AI inference unavailable. No paid fallback.
- Mermaid sequence: scenario-f-all-free-unavailable

## Scenario G — Provider fails during streaming

- Partial output discarded; not presented as complete.
- Bounded recovery: failover within deadline or return error with provenance.
- Partial responses never resumed with a different model.
- Mermaid sequence: scenario-g-provider-streaming-failure

## Scenario H — Sensitive medical request

- Privacy filtering; medical safety validation.
- Routed via medical information profile; MedGemma-compatible model.
- No transmission to unapproved free providers.
- Human-in-the-loop; prohibited actions (diagnosis, prescribing) declined.
- Mermaid sequence: scenario-h-medical-request

## Scenario I — Low-memory device

- Resource manager prevents unsuitable local model loading on 4 GB device.
- Deterministic execution primary fallback.
- Local inference requires explicit resource admission.
- Mermaid sequence: scenario-i-low-memory-device

## Scenario J — Repeated identical request

- Cache determines whether safe response reuse is permitted.
- Exact cache hit returns cached response with provenance; cache bypass for sensitive/freshness-critical requests.
- Mermaid sequence: scenario-j-repeated-request

## Scenario K — Malicious model-generated tool request

- Model proposes a tool; independent permission gateway denies unauthorized execution.
- Tool argument validation; allowlist check.
- Audit record of denial (redacted).
- Mermaid sequence: scenario-k-malicious-tool-request

## Scenario L — User cancels an inference task

- Cancellation propagates through gateway, provider adapter, and in-flight network call.
- Reserved stop capacity; hierarchical cancellation.
- Quota released; partial output discarded.
- Mermaid sequence: scenario-l-user-cancellation

## Mermaid scenario diagrams

### Scenario A — Deterministic command (open Notepad)

```mermaid
sequenceDiagram
    participant U as User
    participant IC as Intent classification
    participant RG[Registered command match]
    participant PG[Permission gate]
    participant MS[Mitra System]
    U->>IC: "Open Notepad"
    IC->>RG: match registered command
    RG-->>IC: deterministic command
    IC->>PG: authorize process launch
    PG-->>IC: approved
    IC->>MS: launch Notepad (bounded execution)
    MS-->>U: Notepad opened
    note over IC,MS: No AI inference occurs
```

### Scenario B — Simple conversation

```mermaid
sequenceDiagram
    participant U as User
    participant IC as Intent classification
    participant GW[Intelligence gateway]
    participant MR[Model router]
    participant PR[Eligible provider]
    participant RV[Response validator]
    U->>IC: "What is the capital of France?"
    IC-->>GW: simple AI task
    GW->>MR: select lightweight free-tier model
    MR-->>GW: provider + model
    GW->>PR: bounded inference
    PR-->>GW: response
    GW->>RV: validate structured output
    RV-->>GW: valid
    GW-->>U: answer with provenance
```

### Scenario C — Complex coding task

```mermaid
sequenceDiagram
    participant U as User
    participant IC as Intent classification
    participant GW[Intelligence gateway]
    participant MR[Model router]
    participant CM[Context manager]
    participant PG[Permission gate]
    participant PR[Coding-capable provider]
    U->>IC: "Refactor this function and add error handling"
    IC-->>GW: coding task
    GW->>CM: targeted repository context (bounded)
    CM-->>GW: prepared context
    GW->>MR: coding-capable model
    GW->>PR: bounded inference + tool requests
    PR-->>GW: proposed tool call
    GW->>PG: authorize file mutation
    PG-->>GW: approve / deny
    GW-->>U: validated result
```

### Scenario D — Multi-source research

```mermaid
sequenceDiagram
    participant U as User
    participant QP[Query planning]
    participant SSD[Search & source discovery]
    participant BR[Browser retrieval]
    participant EV[Evidence validation]
    participant RS[Research synthesis]
    participant CG[Citation generation]
    U->>QP: compare sources and summarize
    QP->>SSD: plan queries
    SSD->>BR: retrieve sources
    BR->>EV: validate evidence
    EV->>RS: synthesize findings
    RS->>CG: generate citations
    CG-->>U: research report with validated citations
```

### Scenario E — Gemini quota exhausted

```mermaid
sequenceDiagram
    participant U as User
    participant GW[Intelligence gateway]
    participant QM[Quota manager]
    participant MR[Model router]
    participant GEM[Gemini provider]
    participant AP[Alternative eligible provider]
    U->>GW: question
    GW->>QM: reserve quota (Gemini)
    QM-->>GW: exhausted
    GW->>MR: evaluate other eligible providers
    MR-->>GW: OpenRouter / Cerebras free-tier eligible
    GW->>AP: bounded inference
    AP-->>GW: response
    GW-->>U: answer no paid fallback
```

### Scenario F — All free providers unavailable

```mermaid
sequenceDiagram
    participant U as User
    participant GW[Intelligence gateway]
    participant QM[Quota manager]
    participant DE[Deterministic execution]
    participant LI[Local inference]
    U->>GW: AI request
    GW->>QM: check all eligible free providers
    QM-->>GW: unavailable
    GW->>DE: deterministic applicable?
    DE-->>GW: yes / no
    note right of GW: Degradation paths are mutually exclusive: deterministic execution, local inference when resources permit, reduced-complexity mode, or AI inference unavailable. Never silently switch to paid inference.
```

### Scenario G — Provider fails during streaming

```mermaid
sequenceDiagram
    participant U as User
    participant GW[Intelligence gateway]
    participant P1[Provider 1]
    participant P2[Provider 2]
    U->>GW: streamed request
    GW->>P1: begin streaming
    P1-->>GW: partial stream
    P1-->>GW: failure mid-stream
    GW->>P2: failover within deadline
    P2-->>GW: complete response
    GW-->>U: response from P2 only
    note right of GW: Partial responses never resumed with a different model
```

### Scenario H — Sensitive medical request

```mermaid
sequenceDiagram
    participant U as User
    participant PF[Privacy filtering]
    participant MSV[Medical safety validation]
    participant MR[Model router]
    participant MG[MedGemma-compatible model]
    participant HL[Human-in-the-loop]
    U->>PF: medical request
    PF-->>PF: redact sensitive data
    PF->>MSV: validate request
    MSV->>MR: medical routing profile
    MR->>MG: MedGemma-compatible model
    MG-->>MR: response
    MSV->>MSV: safety validation
    MSV->>HL: human review
    HL-->>U: response with clinician escalation if needed
    note right of MSV: No transmission to unapproved free providers
```

### Scenario I — Low-memory device (4 GB)

```mermaid
sequenceDiagram
    participant U as User
    participant RM[Resource manager]
    participant GW[Intelligence gateway]
    participant LI[Local inference worker]
    participant DE[Deterministic execution]
    U->>RM: request requiring model
    RM->>RM: check 4 GB RAM pressure
    RM-->>GW: local model unsuitable
    GW->>LI: local inference blocked (no admission)
    GW->>DE: deterministic execution fallback
    DE-->>U: deterministic result
    note right of RM: No permanently loaded large LLM on 4 GB device
```

### Scenario J — Repeated identical request

```mermaid
sequenceDiagram
    participant U as User
    participant GW[Intelligence gateway]
    participant CA[Cache]
    participant PR[Provider]
    U->>GW: request (repeat)
    GW->>CA: compute cache key lookup
    note right of CA: Cache hit and authorized means cached response. Cache miss or bypass means fresh response. No cross-user cache reuse.
    note right of CA: No cross-user cache reuse. Sensitive or freshness critical requests bypass cache.
```

### Scenario K — Malicious model-generated tool request

```mermaid
sequenceDiagram
    participant M as Model
    participant TV[Tool validation]
    participant PG[Permission gate]
    participant AU[Audit (redacted)]
    M->>TV: propose tool call
    TV->>TV: validate schema & allowlist
    TV-->>M: invalid / unauthorized
    TV->>PG: permission decision
    PG-->>TV: deny
    TV->>AU: record denial (redacted)
    AU-->>M: refusal returned
    M-->>U: refusal with reason
    note right of PG: Model cannot authorize its own actions
```

### Scenario L — User cancels an inference task

```mermaid
sequenceDiagram
    participant U as User
    participant GW[Intelligence gateway]
    participant PA[Provider adapter]
    participant QM[Quota manager]
    U->>GW: start inference
    GW->>PA: bounded inference
    U->>GW: cancel
    GW->>PA: propagate cancellation
    PA-->>GW: stopped
    GW->>QM: release quota
    GW-->>U: cancellation confirmed
    note right of GW: Hierarchical cancellation partial output discarded
```

## Validation

Each scenario has a Mermaid sequence diagram above. Scenarios are documentation proposals; none is implemented or tested against runtime behavior.

## Related

- [DETERMINISTIC_EXECUTION.md](DETERMINISTIC_EXECUTION.md) — Scenario A basis.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — Scenarios E, G.
- [QUOTA_MANAGEMENT.md](QUOTA_MANAGEMENT.md) — Scenarios E, F.
- [MEDICAL_INTELLIGENCE.md](MEDICAL_INTELLIGENCE.md) — Scenario H.
- [LOCAL_INFERENCE.md](LOCAL_INFERENCE.md) — Scenario I.
- [INTELLIGENCE_CACHING.md](INTELLIGENCE_CACHING.md) — Scenario J.
- [STRUCTURED_OUTPUTS.md](STRUCTURED_OUTPUTS.md) — Scenario K.
- [AI_SECURITY.md](AI_SECURITY.md) — Scenarios H, K.
