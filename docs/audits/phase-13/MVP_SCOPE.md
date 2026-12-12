# MVP Scope — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Purpose

Propose an initial Minimum Viable Product (MVP) scope for a controlled, nonclinical foundation prototype. This is a proposal requiring owner direction; nothing here is implemented or authorized.

## Guiding constraints

- Documentation-only until owner authorizes implementation (AGENTS.md).
- Windows 10/11 x64, 4 GB baseline, CPU-only, no dedicated GPU.
- Zero cost: no paid fallback or quota evasion.
- Local-first sensitive data; independent non-LLM permission gate fails closed.
- No mandatory Docker/WSL/Python/Node.js for end users.
- No diagnosis, prescribing, or clinical claims (health is NO-GO until reviewed).

## Proposed MVP inclusions

| Item | Rationale | Phase basis |
|---|---|---|
| Rust workspace buildable on MSVC with Clippy clean and tests passing | Foundation hygiene; unblocks everything | Phase 01 |
| Remote Windows CI run | Reproducible builds on target platform | Phase 01 scripts |
| Core crate: task lifecycle state machine (12 states) + cancellation token | Core owns lifecycle (SO-01); single authoritative machine | Phase 02 |
| Core: bounded work queue + resource admission | AGENTS.md invariant; bounded queues | Phase 02 |
| Core: independent permission gate (fail-closed, receipt-based, model cannot self-authorize) | Gate must exist before any effectful work (SO-04) | ADR-0027; `PERMISSION_MODEL.md` |
| Core: SQLite durable storage contract + schema versioning placeholder | Single store owner (SO-07) | Phase 04 |
| Brain: model gateway interface (illustrative traits → concrete contract) | Single gateway owner (SO-03) | Phase 03 |
| CLI (`apps/mitra`): `version`, `foundation-status`, plus a nonclinical "notes/reminders" command skeleton | Basic commands offline per AGENTS.md invariant | Phase 02 apps |
| Graphify refresh incorporating Phases 03–12 docs | Audit baseline currency | Phase 01 graphify rules |
| Archify HTML generation + Mermaid validation unblocked | Validation debt clearance | Validation debt register |

## Proposed MVP exclusions (explicitly out of initial scope)

- Any health / Mitra clinical capability (NO-GO until CSF reviews)
- Local AI inference execution (provider/engine unselected; 4 GB unbenchmarked)
- STT/TTS voice pipeline (engine unselected; misrecognition safety unreviewed)
- Connectors / MCP / OAuth (no provider selected; credential duplication unresolved)
- Browser / research adapter (Obscura identity unresolved)
- Desktop GUI / tray / installer / updates (framework unselected; nothing signed)
- Automation scheduler / Windows background execution (ownership split unresolved)
- Autonomous coding workspace (isolation contract unstated)
- Cloud fallback or paid API usage (zero-cost invariant)
- Any claim of HIPAA/GDPR/India DPDP compliance

## MVP success criteria (proposed)

1. `cargo build` and `cargo check --all-targets` pass on MSVC Windows with zero warnings under the workspace lint config.
2. Clippy and the full test suite pass.
3. Remote Windows CI run succeeds.
4. The permission gate rejects unknown policies by default and logs receipts (unit-tested).
5. Task lifecycle transitions match the single Core state machine (unit-tested).
6. Graphify refresh succeeds and includes Phase 03–12 docs.
7. No raw secrets appear in logs or graph output (automated assertion).

## Rationale

A small, nonclinical MVP focused on Core + CLI keeps the attack surface minimal, lets the permission gate and task lifecycle be adversarially reviewed before any effectful capability exists, and respects the documentation-only boundary until the owner gives direction. Health, voice, connectors, desktop and automation are deliberately deferred.
