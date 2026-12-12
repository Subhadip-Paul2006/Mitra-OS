# Phase 10 Visual Index

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Archify interactive artifacts

| # | Artifact | Type | Source document | Gates |
|---|----------|------|-----------------|-------|
| 1 | windows-system-architecture | Architecture | WINDOWS_ARCHITECTURE.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 2 | api-ffi-boundaries | Architecture | WINDOWS_API_STRATEGY.md, RUST_FFI_INTEGRATION.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 3 | process-window-management | Architecture | PROCESS_MANAGEMENT.md, WINDOW_MANAGEMENT.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 4 | file-system-integration | Architecture | FILE_SYSTEM_INTEGRATION.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 5 | audio-display-hardware | Architecture | AUDIO_HARDWARE.md, DISPLAY_AND_GRAPHICS.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 6 | hardware-capability-registry | Architecture | HARDWARE_CAPABILITIES.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 7 | permission-boundaries | Architecture | WINDOWS_PERMISSIONS.md, SYSTEM_ACTION_POLICIES.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 8 | background-lifecycle | Architecture | BACKGROUND_LIFECYCLE.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 9 | low-memory-architecture | Architecture | LOW_MEMORY_ARCHITECTURE.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 10 | resource-admission | Architecture | RESOURCE_MANAGEMENT.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 11 | windows-security | Architecture | SECURITY_THREAT_MODEL.md, WINDOWS_PERMISSIONS.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |
| 12 | execution-scenarios | Explainer | EXECUTION_SCENARIOS.md | BLOCKED — Archify HTML generation not run (see PHASE_10_VALIDATION_REPORT.md) |

## Mermaid diagrams

All Mermaid diagrams across the Phase 10 Windows documents are blocked from mermaid-cli validation (0 syntax failures required); manually reviewed only (see PHASE_10_VALIDATION_REPORT.md).

## File listing

- `windows-system-architecture.architecture.json` + `.html` + receipts
- `api-ffi-boundaries.architecture.json` + `.html` + receipts
- `process-window-management.architecture.json` + `.html` + receipts
- `file-system-integration.architecture.json` + `.html` + receipts
- `audio-display-hardware.architecture.json` + `.html` + receipts
- `hardware-capability-registry.architecture.json` + `.html` + receipts
- `permission-boundaries.architecture.json` + `.html` + receipts
- `background-lifecycle.architecture.json` + `.html` + receipts
- `low-memory-architecture.architecture.json` + `.html` + receipts
- `resource-admission.architecture.json` + `.html` + receipts
- `windows-security.architecture.json` + `.html` + receipts
- `execution-scenarios.explainer.json` + `.html` + receipts
- `INDEX.md` — this file

## Documentation-only boundary

All Archify artifacts are proposed visualizations, not deployed runtime components. HTML artifacts are generated locally only; no public publication or external submission. Browser-check is expected to fail for architecture diagrams due to the inherited Chrome temp-profile cleanup limitation (same as Phase 08/09).

## Cross-references

- [Phase 10 Windows Architecture Index](../../windows/INDEX.md)
- [Phase 10 ADRs](../../../decisions/INDEX.md) — ADR-0110 through ADR-0123+
- [Phase 09 Visual Index](../phase-09/INDEX.md) — coding visual baseline
