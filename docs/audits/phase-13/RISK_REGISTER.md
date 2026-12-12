# Risk Register — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Severity:** CRITICAL / HIGH / MEDIUM / LOW  
**Date:** 2026-12-11

## Purpose

Register risks to the proposed architecture and its path to implementation. Each risk carries an ID, category, severity, likelihood, mitigation and status. Risks derive from audit findings (SF-, CSF-, CP-, AD-, RG- IDs) and from the absence of any implemented runtime.

## Register

| ID | Category | Severity | Likelihood | Risk | Mitigation | Status | Linked findings |
|---|---|---|---|---|---|---|---|
| RK-01 | Engineering | HIGH | High | No runtime exists; architecture may prove unimplementable as documented | Stage 0: MSVC verification, full-workspace build, remote Windows CI before any feature work | Open | SF-02, RG-06 |
| RK-02 | Security | HIGH | High | Permission gateway owner unassigned → inconsistent authorization decisions at implementation time | Assign Core as gate owner (SO-04); amend `SUBSYSTEM_BOUNDARIES.md`; security review before implementation | Open | CP-03, SF-01, AD-03 |
| RK-03 | Security | HIGH | High | Mandatory validation blocked → security diagrams/artifacts cannot be machine-verified | Clear VD-01/VD-02/VD-03 once environment permits; treat manual review as insufficient | Open | SF-04, VD-01/02/03 |
| RK-04 | Security | HIGH | High | Credential store duplicated across 4 docs → inconsistent revocation, token leakage risk | Connect owns OAuth lifecycle; Core owns store abstraction + DPAPI policy; document revocation propagation | Open | CP-04, SF-03, RG-15 |
| RK-05 | Clinical | HIGH | High | Health capability implemented without independent clinical/legal/security review | NO-GO for health until qualified reviews complete; information-only boundary enforced by gate | Open | CSF-01, CSF-02, CSF-05 |
| RK-06 | Performance | HIGH | High | 4 GB / CPU-only budgets unbenchmarked → compatibility claim unverifiable | Canonical resource budget doc (SO-16); benchmarks on 4 GB Windows device before claiming compatibility | Open | CP-10, SF-09, RG-06 |
| RK-07 | Engineering | MEDIUM | Medium | Two task lifecycle state machines (Phase 02 vs Phase 08) → inconsistent cancellation/scheduling behavior | Core owns lifecycle; Tasks owns scheduling; map Phase 08 states as extensions | Open | CP-01, SF-07 |
| RK-08 | Engineering | MEDIUM | Medium | Background execution ownership split (Phases 08/10/12) → conflicting startup/tray/service behavior | Phase 10 `BACKGROUND_LIFECYCLE.md` canonical for registration; System owns execution models | Open | CP-02, SF-09 |
| RK-09 | Security | MEDIUM | Medium | LLM self-authorization not enforced (no gate exists) | Gate enforces model-cannot-self-authorize before model integration | Open | SF-05 |
| RK-10 | Security | MEDIUM | Medium | Health isolation at UI level only → health data may leak via general memory/search | Enforce at Core storage layer with separate encryption | Open | SF-06, CSF-03 |
| RK-11 | Engineering | MEDIUM | Medium | Emergency cancellation semantics duplicated → inconsistent stop behavior across voice/automation/dashboard | Core `CANCELLATION.md` canonical; single cancellation token propagated everywhere | Open | CP-08, SF-07 |
| RK-12 | Engineering | MEDIUM | Medium | Recovery contracts duplicated (Phase 02/08) + crash diagnostics → unclear recovery owner | Core owns durable recovery; Desktop owns crash diagnostics UI | Open | CP-09 |
| RK-13 | Deployment | MEDIUM | Medium | No installer, code signing or update flow → distribution cannot be verified or rolled back safely | Select format; build/sign installer; verify update flow and rollback | Open | SF-08, RG-12 |
| RK-14 | Data | MEDIUM | Medium | No migration strategy, encryption-at-rest spec, key management, backup verification, or deletion schedules | Single Core storage contract; security review of encryption and key management | Open | Data audit, RG-13 |
| RK-15 | Engineering | MEDIUM | Medium | No coding workspace isolation contract vs Core permission gate → unsafe file writes possible | Define isolation contract; human approval before write; command allowlist | Open | SO-21, RG-14 |
| RK-16 | Voice | MEDIUM | Medium | No STT/TTS/wake-word engine selected; offline and misrecognition safety unverified | Engine selection; 4 GB benchmarking; misrecognition safety review incl. health/emergency intents | Open | Voice audit, CSF-04, CSF-06 |
| RK-17 | AI | MEDIUM | Medium | No provider or local inference engine selected; quota enforcement unimplemented | Select providers against zero-cost invariant; implement quota policy; hallucination-control tests | Open | AI audit, RG-02 |
| RK-18 | Clinical | MEDIUM | Medium | Multilingual health content accuracy unreviewed (EN/HI/BN) | Clinical review of translated content before release | Open | CSF-06 |
| RK-19 | Compliance | LOW | Low | No regulatory compliance claim can be made; risk of inadvertent HIPAA/GDPR/India DPDP claims | Legal review; explicitly disclaim compliance until reviewed | Open | CSF-05, RG-09 |
| RK-20 | Documentation | LOW | Low | Graphify status reporting inconsistent across phases → audit baseline may be stale | Run Graphify refresh once CLI available; verify Phase 10–12 doc inclusion | Open | CP-11, VD-03 |
| RK-21 | Process | LOW | Low | All 152 ADRs PROPOSED; none ratified → no architectural commitment exists | Owner ratifies/declines ADRs before implementation; create supersession chains | Open | AD-01, AD-02 |

## Severity summary

- HIGH: RK-01, RK-02, RK-03, RK-04, RK-05, RK-06
- MEDIUM: RK-07 through RK-18
- LOW: RK-19, RK-20, RK-21

## Top six risks (must be addressed before implementation)

RK-01 (no runtime), RK-02 (gate ownership), RK-03 (validation blocked), RK-04 (credential duplication), RK-05 (clinical review), RK-06 (4 GB benchmarks).

## Status convention

Open = not yet mitigated. No risk is closed: nothing has been implemented or measured in this audit.
