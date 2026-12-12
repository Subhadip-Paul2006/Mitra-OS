# Temporal Memory

**Status: PROPOSED; documentation only; no temporal memory implemented.**
**Execution mode: documentation only.**

## Purpose

Define how Mitra handles information that changes over time: preference changes, project architecture changes, rescheduled meetings, provider pricing changes, obsolete preferences.

## Temporal fields

| Field | Description |
|-------|-------------|
| creation_time | When the memory record was created |
| observation_time | When the fact was observed in the real world |
| effective_time | When the fact becomes effective |
| last_verification_time | When the fact was last verified |
| expiration_time | When the fact expires |
| supersedes | Reference to the memory record this record replaces |

## Supersession relationships

When a memory is updated (e.g., user changes preferred name), the new record supersedes the old record via the `supersedes` field. Both records are retained; the old record is marked inactive. This enables historical retrieval: "what was the user's preferred name before the change?"

## Retrieval preferences

- Prefer recent evidence for current-state questions.
- Prefer older records for historical questions ("what was X at time T?").
- Prefer verified records over unverified ones.
- Prefer explicitly stated facts over inferred preferences.

## Conflict resolution

When multiple memory records conflict:

1. Check expiration: exclude expired records.
2. Check verification: prefer recently verified records.
3. Check recency: prefer records with the most recent effective_time.
4. Check source: prefer explicitly stated facts over inferred preferences.
5. If still unresolved: flag for user clarification.

## Clarification behavior

When conflicts cannot be automatically resolved:

- Present the conflicting records to the user with provenance.
- Ask the user which record is correct.
- Record the user's choice as a new memory revision.
- Update confidence scores accordingly.

## Mermaid temporal memory diagram

```mermaid
flowchart TD
    Create[Create memory record] --> Fields[Temporal fields: creation, observation, effective, expiration, last_verified]
    Fields --> Store[Store in SQLite]
    Store --> Retrieve[Retrieval request]
    Retrieve --> Expired{Expired?}
    Expired -- Yes --> Exclude[Exclude from results]
    Expired -- No --> Conflict{Multiple versions?}
    Conflict -- Yes --> Supersede[Apply supersession: prefer latest effective_time]
    Conflict -- No --> Verify{Verified recently?}
    Verify -- No --> Deprioritize[Deprioritize unverified]
    Verify -- Yes --> Rank[Rank by recency + confidence]
    Supersede --> Rank
    Deprioritize --> Rank
    Rank --> Unresolved{Still conflicting?}
    Unresolved -- Yes --> Clarify[User clarification]
    Unresolved -- No --> Return[Return resolved result]
    Clarify --> Record[Record user choice as revision]
    Record --> Return
```

## Examples

| Scenario | Temporal handling |
|----------|-------------------|
| User changes preferred name | New record supersedes old; old retained as inactive |
| Project changes architecture | New project_context record with updated effective_time |
| Meeting rescheduled | New prospective memory record; old expires |
| Provider changes pricing | New semantic memory record with updated observation_time |
| Preference becomes obsolete | expiration_time reached; record excluded from retrieval |

## Related

- [DATA_MODEL.md](DATA_MODEL.md) — memory_record temporal fields.
- [MEMORY_CONSOLIDATION.md](MEMORY_CONSOLIDATION.md) — expiration and archiving.
- [MEMORY_RETRIEVAL.md](MEMORY_RETRIEVAL.md) — conflict handling in retrieval.
- [ADR-0049](../../../decisions/ADR-0049.md) — temporal memory decision.