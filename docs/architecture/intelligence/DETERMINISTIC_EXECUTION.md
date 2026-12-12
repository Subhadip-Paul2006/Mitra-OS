# Deterministic-First Execution

**Status: PROPOSED; documentation only; no runtime component implemented.**

## Principle

AI inference is optional for deterministic tasks. Tasks that can be handled by registered commands, pattern matching, or typed schemas must bypass AI entirely. An AI model must not become the entire operating architecture.

## AI vs non-AI concerns

| Concern | AI reasoning | Deterministic execution | Information retrieval | Tool execution | Workflow orchestration | Response validation |
|---|---|---|---|---|---|---|
| Role | Summarize, reason, generate | Open Notepad, show time, cancel task | Search local store, fetch document | Launch app, run command | Schedule, sequence, retry | Schema-check, refuse malformed output |
| Certainty | Probabilistic | Exact | Source-bound | Effect-bounded | Policy-driven | Deterministic |
| Authorization | Gateway + permission gate | Permission gate only | Read policy | Independent authorization | Orchestration policy | Validation gate |

## Tasks that normally bypass AI

- Open Notepad.
- Display the current time.
- Start an existing timer.
- Cancel a task.
- Show CPU utilization.
- Adjust supported system settings.
- Display an existing reminder.
- Retrieve an exact local calendar event.
- Launch a registered application.
- Execute a previously authorized deterministic workflow.

## Intent classification methods (in priority order)

1. **Registered command matching** — exact match against the capability registry.
2. **Keyword and pattern matching** — deterministic regex/keyword rules for common intents.
3. **Typed command schemas** — structured input that maps directly to a command.
4. **Rule-based intent classification** — rule engine over normalized text features.
5. **Optional lightweight classifiers** — small local model only when rules are ambiguous and resources permit.
6. **LLM-based fallback** — only for genuinely ambiguous requests, within quota and privacy bounds.

## Ambiguity handling

- Do not execute uncertain destructive commands based solely on approximate text matching.
- Ambiguous requests must trigger a clarification prompt before any consequential action.
- If classification confidence is below threshold, route to LLM fallback or decline with explanation.

## Routing categories

- Deterministic command
- Simple AI task
- Complex reasoning
- Coding task
- Research task
- Multimodal task
- Medical information request
- Unsupported request

## AI necessity decision tree

```mermaid
flowchart TD
    Request[User request] --> Match{Registered command match?}
    Match -- Yes --> Deterministic[Handle deterministically; no AI]
    Match -- No --> Pattern{Keyword/pattern match?}
    Pattern -- Yes --> Deterministic
    Pattern -- No --> Schema{Typed command schema?}
    Schema -- Yes --> Deterministic
    Schema -- No --> Rules{Rule-based classification confident?}
    Rules -- Yes --> Deterministic
    Rules -- No --> Lightweight{Lightweight classifier available + resources?}
    Lightweight -- Yes --> LC[Lightweight classifier]
    LC -->|Confident| Deterministic
    LC -->|Ambiguous| Clarify[Clarification prompt]
    Lightweight -- No --> LLMF{LLM fallback within quota & privacy?}
    LLMF -- Yes --> AI[AI task; bounded inference]
    LLMF -- No --> Decline[Decline with explanation]
    Clarify -->|Resolved| Deterministic
    Clarify -->|Unresolved| Decline
    Deterministic --> Gate[Permission gate for consequential actions]
    AI --> Gate
```

- Do not execute uncertain destructive commands based solely on approximate text matching.
- Ambiguous requests trigger a clarification prompt before any consequential action.

## Related

- [INTELLIGENCE_GATEWAY.md](INTELLIGENCE_GATEWAY.md) — intent classification is gateway responsibility #2–3.
- [MODEL_ROUTING.md](MODEL_ROUTING.md) — routing categories feed model selection.
- [AI_SECURITY.md](AI_SECURITY.md) — destructive actions require independent authorization.
