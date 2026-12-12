# Personalization

**Status: PROPOSED; documentation only; no personalization implemented.**
**Execution mode: documentation only.**

## Purpose

Define how Mitra adapts to an individual user while preserving user control over personal data.

## Personalization categories

| Category | Examples | Scope |
|----------|----------|-------|
| Preferred name | Display name | Global |
| Preferred language | UI and response language | Global |
| Communication style | Formal, casual, concise, verbose | Global or project |
| Daily routine | Work hours, meeting times | Global |
| Common applications | Frequently used apps | Global or project |
| Frequently used commands | Common CLI commands | Global or project |
| Project preferences | Repo-specific conventions | Project |
| Model preferences | Preferred AI models | Global |
| Notification preferences | How and when to notify | Global |
| Accessibility requirements | Screen reader, high contrast, etc. | Global |
| User-approved recurring workflows | Regularly repeated tasks | Global or project |

## Preference types

| Type | Description | Precedence |
|------|-------------|------------|
| Explicit preferences | User directly stated | Highest |
| Inferred preferences | Derived from behavior | Medium |
| Temporary session preferences | Session-scoped only | Low (session) |
| Project-specific preferences | Scoped to a project | Medium (project) |
| Global preferences | Apply across all contexts | Medium (global) |

## Precedence and conflict resolution

1. The latest explicit user instruction overrides incompatible inferred preferences.
2. Project-specific preferences override global preferences within the project scope.
3. Explicit preferences override inferred preferences at the same scope.
4. Temporary session preferences expire at session end.
5. Conflicts at the same scope and type are resolved by recency (most recent wins).

## User controls

Users can:

- Inspect all stored personalization data.
- Correct inaccurate preferences.
- Disable personalization features independently.
- Delete individual preferences or all personalization data.
- Override any inferred preference with an explicit instruction.

Disabling personalization does not delete all memory; it only stops adaptive behavior.

## Mermaid personalization lifecycle

```mermaid
flowchart TD
    Input[User input or behavior] --> Detect{Detect preference?}
    Detect -- Explicit --> ExplicitStore[Store as explicit preference]
    Detect -- Implicit --> Infer[Infer preference]
    Infer --> Confidence{Confidence threshold?}
    Confidence -- Yes --> ImplicitStore[Store as inferred preference]
    Confidence -- No --> Drop[Do not store]
    ExplicitStore --> Override[Override conflicting inferred preferences]
    ImplicitStore --> Override
    Override --> Apply[Apply to responses within scope]
    UserCtrl[User control] --> Inspect[Inspect preferences]
    UserCtrl --> Correct[Correct preferences]
    UserCtrl --> Disable[Disable personalization]
    UserCtrl --> Delete[Delete preferences]
    Disable --> NoAdapt[No adaptive behavior]
    Delete --> Removed[Preference removed]
```

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — preference schema.
- [MEMORY_TAXONOMY.md](MEMORY_TAXONOMY.md) — semantic memory category.
- [MEMORY_INGESTION.md](MEMORY_INGESTION.md) — admission pipeline for preferences.
- [MEMORY_SECURITY.md](MEMORY_SECURITY.md) — sensitive-data handling.
- [ADR-0051](../../../decisions/ADR-0051.md) — user-controlled forgetting.