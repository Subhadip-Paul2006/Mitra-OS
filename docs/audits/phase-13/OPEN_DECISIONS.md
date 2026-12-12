# Open Decisions — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Purpose

Explicit decisions requiring owner direction. None is implemented; none is authorized by this audit.

## Owner decisions required

| # | Decision | Options | Recommended | Linked artifacts |
|---|---|---|---|---|
| OD-01 | Proceed beyond documentation-only? | Yes / No / Defer | Defer until Stage 0 prerequisites complete | AGENTS.md execution boundary; `EXECUTIVE_ASSESSMENT.md` |
| OD-02 | Permission gate owner | Core / new independent crate / other | Core (independent gate per ADR-0027) | `SUBSYSTEM_OWNERSHIP_MATRIX.md` SO-04; `SUBSYSTEM_BOUNDARIES.md` amendment |
| OD-03 | Task lifecycle: single machine | Core 12-state only / dual Core + Automate | Core owns lifecycle; Automate states are extensions | `CROSS_PHASE_CONSISTENCY.md` CP-01 |
| OD-04 | Windows background execution canonical reference | Phase 10 `BACKGROUND_LIFECYCLE.md` / Phase 08 / Phase 12 / new consolidated doc | Phase 10 document canonical; others cross-reference | CP-02; `WINDOWS_FEASIBILITY.md` |
| OD-05 | Credential store owner + DPAPI decision | Core + DPAPI / Core + other OS store / split | Core owns abstraction; DPAPI candidate evaluated, not selected | CP-04; `SECRET_MANAGEMENT.md` |
| OD-06 | GUI framework | Tauri / Slint / egui / WinUI 3 / Windows App SDK / WebView2 / Native Win32 | Not yet selectable; evaluate against 4 GB + accessibility | `DESKTOP_DISTRIBUTION_AUDIT.md` |
| OD-07 | AI provider / local inference engine | Gemini / OpenRouter / Cerebras / Groq / NVIDIA NIM / HF / llama.cpp / Candle / ONNX / none yet | None yet; evaluate against zero-cost invariant and 4 GB baseline | `AI_ARCHITECTURE_AUDIT.md` |
| OD-08 | Voice STT/TTS/wake-word engines | Not yet selected | Not yet selectable; benchmark on 4 GB first | `VOICE_ARCHITECTURE_AUDIT.md` |
| OD-09 | Connector / browser / Obscura commitment | Select providers / defer | Defer until Obscura identity disambiguated and provider chosen | `CONNECTOR_RESEARCH_AUDIT.md` CP-11/SO-23 |
| OD-10 | Health capability | Proceed / defer indefinitely | Defer until independent clinical, legal, security review | `CLINICAL_SAFETY_FINDINGS.md` (NO-GO) |
| OD-11 | Validation debt clearance | Clear VD-01/VD-02/VD-03 when environment permits / accept permanent block | Clear when `node`/`graphify` authorized | `VALIDATION_DEBT_REGISTER.md` |
| OD-12 | ADR ratification | Ratify all / ratify subset / decline all before implementation | Ratify or decline all 152; create supersession chains | `ADR_AUDIT.md` |

## Decisions deferred by design (not owner decisions today)

- Provider cost terms and privacy terms: cannot be evaluated until OD-07/OD-08 are resolved.
- Encryption-at-rest algorithm and key management: deferred to Stage 1 security review.
- Health compliance (HIPAA/GDPR/India DPDP): explicitly not claimed; deferred to legal review.

## Record

These decisions were open at audit completion (2026-12-11). When any is decided, update the linked artifact and record the decision date and rationale there.
