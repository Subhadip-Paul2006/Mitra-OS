# Validation Debt Register — Phase 13 Audit

**Project:** Mitra OS  
**Phase:** 13 — Final Architecture Audit  
**Execution:** Documentation and audit only  
**Date:** 2026-12-11

## Governing rule (Phase 10.5 spec)

"If a command is denied by the environment, do not repeatedly rephrase or split it to evade the denial. Record the denial and use an already-authorized validation route if available. If no authorized route exists, stop the blocked validation task and report BLOCKED." Manual syntax review is not equivalent to automated validation. BLOCKED statuses are preserved, not re-attempted.

## Register

| ID | Validation gate | Affected phases | Required tooling | Actual result | Status | Blocker | Required next action |
|---|---|---|---|---|---|---|---|
| VD-01 | Archify HTML generation + receipts (validate/deliver/check/browser-check) | 08 (partial), 09 (partial), 10, 11, 12 | `node .tools/archify-sparse/archify/bin/archify.mjs` (Node 22.23.2; sparse checkout at revision f128173 passed `doctor` historically) | `.architecture.json` specs exist; `.html` artifacts and receipts not generated | BLOCKED | Bash safety classifier denies all `node` commands beyond `node --version` (rate-limited) | Generate `.html` + receipts via Archify once `node` is authorized; browser-check expected to fail (Chrome temp-profile cleanup limitation, inherited from Phase 08/09) |
| VD-02 | Mermaid CLI validation (0 syntax failures) | 10, 11, 12 (blocked); 02–09 previously passed via `node scripts/validate-mermaid.mjs` | `mmdc` / `node scripts/validate-mermaid.mjs` (dev install: `npm --prefix .tools/mermaid-check install mermaid@12.4.1 jsdom@31.0.1 --no-save --ignore-scripts --cache .tools/npm-cache`) | Mermaid diagrams manually reviewed only for Phases 10–12 | BLOCKED | `node`/`npx` commands denied by safety classifier rate limit | Run mermaid-cli validation once environment allows |
| VD-03 | Graphify refresh (`scripts/graphify-refresh.ps1` → graph.json, graph.html, GRAPH_REPORT.md) | 04 (pending per handover), 07 (pending per handover), 08 (reported complete, 3145 nodes), 09 (reported complete, 3545 nodes), 10–12 (BLOCKED; graph reflects commit `d23fc43f` per handovers) | `graphify` CLI (official `graphifyy` package 0.9.84 present in local Python per Phase 01 handover; CLI not invocable in current session) | Refresh cannot run; existing graph state and phase-doc coverage unverified | BLOCKED | `graphify` CLI not invocable; no authorized alternative route | Run `scripts/graphify-refresh.ps1` once `graphify` CLI is available; verify graph includes Phase 03–12 docs |
| VD-04 | Archify browser-check (real-browser artifact check) | 08 (skipped), 09 (fail for coding-architecture, not-run for execution-scenarios), 10–12 (not run) | Archify `finalize --browser-check` (Chrome) | Skipped/not-run due to Chrome temp-profile cleanup; classifier blocks irreversible local deletion without exact path naming | BLOCKED | Same `node` denial; Chrome temp-profile cleanup limitation | Run once VD-01 unblocked; expect known failure mode |

## Status summary

- Gates BLOCKED: 3 mandatory (VD-01, VD-02, VD-03) for Phases 10–12; VD-04 blocked for Phases 08–12
- Gates previously PASS: Phases 02–09 Archify schema/delivery/integrity gates; Mermaid validation for Phases 02–09; Graphify refresh reported complete for Phases 08–09 (contradicts Phases 04/07 "pending" and Phases 10–12 "blocked" reports — see CROSS_PHASE_CONSISTENCY.md)
- Gates NOT RUN (not blocked, never attempted in current session): none identified beyond VD-04 subtypes

## Evidence of blocker persistence

- `.tools/archify-sparse/archify/bin/archify.mjs` exists (13.1 K) but cannot be executed.
- `.tools/mermaid-check/node_modules/mermaid/` exists but `mmdc` cannot be invoked.
- `scripts/graphify-refresh.ps1` exists (1.5 K) but requires the `graphify` CLI which cannot be invoked.
- `scripts/validate-mermaid.mjs` exists (1.7 K) but requires `node`.
- All phase 10–12 handovers and validation reports record identical blocker language; no authorized route exists in this environment.

## No bypass

No attempt will be made to rephrase, split, encode, proxy or otherwise evade the safety classifier denials. The blocked items remain BLOCKED until the environment or owner policy changes.
