# Memory Explorer — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No GUI code, memory integration, or health memory exposure is added by this document. All proposed functionality remains UNIMPLEMENTED.

## Purpose

Define the proposed memory explorer integrated with Phase 04 memory architecture: searchable memory, memory provenance, correction, deletion, retention controls, privacy categories, export, access history. Sensitive health memory remains isolated; not exposed through general memory search.

## Core behaviors

- **Searchable memory**: search across user memories with filters by category, date, source.
- **Memory provenance**: each memory shows source, confidence, and verification status.
- **Correction**: user may correct a memory; correction logged.
- **Deletion**: user may delete a memory; deletion confirmed before execution.
- **Retention controls**: per-category retention policy; expired memories flagged for review.
- **Privacy categories**: general, health, connector, coding, research; each with separate handling.
- **Export**: memory exportable; export includes provenance; health memory excluded unless user explicitly includes it.
- **Access history**: log of who/what accessed each memory and when.

## Health memory isolation

- Health memory is separated from general memory (Phase 04 baseline).
- Health memory is NOT exposed through general memory search.
- Health memory accessed only through the isolated health interface (feature-gated, Phase 11).

## Error states

- Memory not found: "Memory not found" with dismiss action.
- Deletion failed: "Deletion failed" with retry action.
- Health memory access denied: "Health memory isolated" with health feature-gate explanation.

## Cross-references

- [Desktop Architecture](DESKTOP_ARCHITECTURE.md)
- [Information Architecture](INFORMATION_ARCHITECTURE.md)
- [Privacy and Permission Center](PRIVACY_PERMISSION_CENTER.md)
- [Phase 04 Memory Architecture](../../memory/INDEX.md) — baseline (reference only)
- [Phase 11 Health Memory](../../health/HEALTH_MEMORY.md) — isolation rules (reference only)
- [User Journeys](USER_JOURNEYS.md)
- [Requirements Traceability](REQUIREMENTS_TRACEABILITY.md)
- [Engineering constitution](../../../AGENTS.md)
