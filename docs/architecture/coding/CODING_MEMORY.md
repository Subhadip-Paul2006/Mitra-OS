# Coding Memory

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Integrate with Phase 04 memory architecture. Design memory for project structure, user-approved conventions, architecture decisions, known failures, previous fixes, test outcomes, build environment, session checkpoints, and coding preferences. Distinguish verified source facts from historical observations, inferred suggestions, and stale memory. Require source verification before using old memory to modify current code. Do not persist secrets into general project memory.

## Memory items

| Item | Meaning | Trust level |
|------|---------|-------------|
| Project structure | Directory layout, key files | Verified (from inspection) |
| User-approved conventions | Coding style, patterns | User-approved |
| Architecture decisions | ADRs, design docs | Verified (from docs) |
| Known failures | Past bugs and fixes | Historical (verify before use) |
| Previous fixes | Past code changes | Historical (verify before use) |
| Test outcomes | Past test results | Historical (verify before use) |
| Build environment | Tool versions, dependencies | Verified (current) |
| Session checkpoints | Session recovery points | Verified (from checkpoints) |
| Coding preferences | User preferences | User-approved |

## Memory trust levels

| Level | Meaning | Usage rule |
|-------|---------|------------|
| Verified | Confirmed against current source | Safe to use |
| User-approved | Explicitly approved by user | Safe to use |
| Historical | Past observation; may be stale | Verify before use |
| Stale | Known to be outdated | Do not use |

## Source verification

- Before using old memory to modify current code, verify against current source.
- Memory items tagged with verification timestamp.
- Stale items flagged for refresh.
- User prompted when critical memory is unverified.

## Secrets exclusion

- Credentials, API keys, tokens never persisted into general project memory.
- Secrets stored only in secure credential store (Phase 06).
- Memory audits check for secret leakage.

## Memory integration with Phase 04

- Project structure stored as source catalog entries.
- Coding conventions stored as project memory.
- Architecture decisions stored as ADR references.
- Known failures and fixes stored as project memory entries.
- Session checkpoints stored via Task Persistence Adapter (Phase 08).

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [CONTEXT_ENGINEERING.md](CONTEXT_ENGINEERING.md) — memory as context source.
- [CHECKPOINTS_AND_ROLLBACK.md](CHECKPOINTS_AND_ROLLBACK.md) — session checkpoints.
- docs/architecture/memory/INDEX.md — Phase 04 memory architecture.
- docs/security/DATA_PRIVACY.md — data privacy.

## Documentation-only boundary

No coding memory adapter exists. No project memory, known failures, previous fixes, or session checkpoints are implemented. All concepts are proposed contracts inside Markdown only.
