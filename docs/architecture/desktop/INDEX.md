# Desktop Architecture Index — Phase 12

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, GUI code, health API implementation, installer, system setting change, or registry modification is changed by these documents. All proposed functionality remains UNIMPLEMENTED.

## Purpose

This directory defines the proposed Mitra OS desktop product experience: a Windows-native personal AI interface for Windows 10/11 x64, local-first, targeting 4 GB / 8 GB / 16 GB+ RAM profiles without a dedicated GPU. All components, invariants, scenarios, ADRs, and contracts are proposed architecture documentation. Phase 12 inherits Phase 11's PARTIAL acceptance status (documentation complete, mandatory validation BLOCKED). No implementation is authorized without owner direction. Do not start Phase 13.

## Documentation inventory (32 files)

| # | Document | Key content |
|---|----------|-------------|
| 1 | INDEX.md | Directory index, boundaries, documentation-only disclaimer |
| 2 | DESKTOP_ARCHITECTURE.md | Desktop application shell, trust boundaries, integration with Phases 02–11 |
| 3 | GUI_FRAMEWORK_FEASIBILITY.md | Tauri, Slint, egui, WinUI 3, Windows App SDK, WebView2 evaluation |
| 4 | INFORMATION_ARCHITECTURE.md | Navigation hierarchy, responsive layouts, keyboard navigation, empty states |
| 5 | DASHBOARD.md | Main dashboard, status summary, loading/error/offline states |
| 6 | CONVERSATION_INTERFACE.md | Streaming responses, Markdown, tool indicators, citations, error recovery |
| 7 | VOICE_INTERFACE.md | Wake-word, push-to-talk, listening indicator, EN/HI/BN language support |
| 8 | SYSTEM_TRAY.md | Tray icon, assistant status, quick chat, minimize/close/exit behavior |
| 9 | COMMAND_LAUNCHER.md | Global command palette, keyboard shortcut, Phase 10 hotkey integration |
| 10 | AUTOMATION_DASHBOARD.md | Active/queued/scheduled/paused/failed tasks, cancellation, approval |
| 11 | CODING_WORKSPACE.md | Repository selection, diff review, test results, checkpoints, rollback |
| 12 | RESEARCH_WORKSPACE.md | Research sessions, source lists, citations, evidence summaries |
| 13 | MEMORY_EXPLORER.md | Searchable memory, provenance, correction, deletion, retention |
| 14 | CONNECTOR_MANAGEMENT.md | Available connectors, connected accounts, permissions, revocation |
| 15 | MODEL_MANAGEMENT.md | Local models, cloud providers, capability, resource requirements, quotas |
| 16 | PRIVACY_PERMISSION_CENTER.md | Microphone, camera, file, application, connector, cloud permissions |
| 17 | NOTIFICATION_CENTER.md | Task completion, approval requests, errors, security alerts |
| 18 | SETTINGS.md | Language, theme, accessibility, voice, models, privacy, updates |
| 19 | ONBOARDING.md | First-run onboarding, device capability, privacy choice, language |
| 20 | ACCOUNT_IDENTITY.md | Local user profile, optional cloud identity, reauthentication |
| 21 | APPLICATION_LIFECYCLE.md | First launch, startup, shutdown, crash, recovery, sleep/resume |
| 22 | INSTALLATION_PACKAGING.md | MSIX, MSI, WiX, portable distribution, per-user/per-machine |
| 23 | UPDATE_ARCHITECTURE.md | Update discovery, manifest verification, rollback, recovery |
| 24 | BACKUP_RESTORE_UNINSTALL.md | Settings/memory backup, restore verification, uninstall cleanup |
| 25 | CRASH_DIAGNOSTICS.md | Crash detection, diagnostic bundles, privacy redaction, safe restart |
| 26 | ACCESSIBILITY.md | Keyboard navigation, screen readers, high contrast, reduced motion |
| 27 | PERFORMANCE_PROFILES.md | 4 GB Ultra Lite, 8 GB Balanced, 16 GB+ Performance; future benchmarks |
| 28 | UI_SECURITY.md | UI security threat model, threats mapped to controls and future tests |
| 29 | USER_JOURNEYS.md | 30+ required user journeys with Mermaid diagrams and acceptance criteria |
| 30 | TECHNOLOGY_FEASIBILITY.md | Desktop technology candidate evaluations; all claims UNVERIFIED |
| 31 | REQUIREMENTS_TRACEABILITY.md | MITRA-DESKTOP*, MITRA-GUI*, MITRA-TRAY*, etc. traceability matrix |
| 32 | IMPLEMENTATION_CONTRACT.md | Proposed Rust module boundaries, IPC contracts, UI state model |

## Architecture decision records

Beginning at ADR-0138 (Phase 11 created ADR-0124 through ADR-0137). All PROPOSED.

## Visual directory

`docs/architecture/visuals/phase-12/` — proposed Archify specifications for desktop architecture (see Phase 12 Visual Index once created).

## Constraints that apply

- Documentation-only boundary: no Rust source, Cargo changes, crates, runtime dependencies, GUI code, installers, or registry changes.
- Zero cost: no paid fallback, no quota evasion, no paid inference.
- Mitra OS is a desktop application layer, not a Windows replacement.
- Ordinary features must not require administrator privileges.
- Health features remain isolated and disabled until separately authorized.
- Health data kept local by default; excluded from Graphify indexing.
- A non-LLM permission gate must authorize consequential actions.
- All resource budgets UNBENCHMARKED; all compatibility/regulatory claims UNVERIFIED.
- No commit or push without owner direction.
- Do not start Phase 13.

## Cross-references

- [Phase 12 Roadmap](../../roadmap/PHASE_12.md)
- [Phase 12 Handover](../../handovers/PHASE_12_HANDOVER.md)
- [Phase 11 Health Architecture Index](../../health/INDEX.md)
- [Phase 11 Handover](../../handovers/PHASE_11_HANDOVER.md) — PARTIAL, inherited blockers
- [Phase 11 Validation Report](../../handovers/PHASE_11_VALIDATION_REPORT.md)
- [Engineering constitution](../../../AGENTS.md) — invariants and boundaries
