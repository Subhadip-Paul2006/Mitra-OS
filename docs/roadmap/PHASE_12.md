# Phase 12 Roadmap — Desktop UI, System Tray, Installation, Packaging, Updates and Application Lifecycle Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, GUI code, installer, system setting change, or registry modification is changed by this document. All proposed functionality remains UNIMPLEMENTED.

## Overview

Phase 12 defines the proposed Mitra OS desktop product experience: a Windows-native personal AI interface layer for Windows 10/11 x64, local-first, targeting 4 GB / 8 GB / 16 GB+ RAM profiles without a dedicated GPU. Mitra OS is a desktop application layer, not a Windows replacement. All components, invariants, scenarios, ADRs, and contracts are proposed architecture documentation. Phase 12 inherits Phase 11's PARTIAL acceptance status (documentation complete, mandatory validation BLOCKED). No implementation is authorized without owner direction. Do not start Phase 13.

## Scope

The proposed Mitra OS desktop includes:

- Desktop Application Shell, Main Window Manager
- System Tray Controller, Global Command Launcher
- Conversation Interface, Voice Interaction Panel
- Task Activity Center, Automation Dashboard
- Memory Explorer, Connector Manager
- Coding Workspace, Research Workspace
- Health Feature Gate (optional, disabled until separately authorized)
- Notification Center, Settings Manager
- Privacy and Permission Center
- Model Management Panel, Account and Identity Manager
- Local IPC Client, Application Lifecycle Manager
- Installer and Update Coordinator, Diagnostics and Recovery UI

## Key constraints

- Zero cost: no paid fallback or quota evasion
- Documentation-only boundary: no Rust source, Cargo changes, crates, runtime dependencies, GUI code, installers, or registry changes
- No commit, push, publish, or start Phase 13 without owner direction
- A non-LLM permission gate must authorize consequential actions
- Mitra OS is a desktop application layer, not a Windows replacement
- Ordinary features work without administrator privileges
- Health features isolated and disabled until separately authorized
- Health data kept local by default; excluded from Graphify indexing
- Windows 10/11 x64, 4 GB RAM, no dedicated GPU target; validation required before claiming compatibility
- No mandatory Docker, WSL, Python, or Node.js for end users
- All resource budgets UNBENCHMARKED; all compatibility/regulatory claims UNVERIFIED

## Deliverables

### Desktop architecture documents (32 files)

All under `docs/architecture/desktop/`:

| # | Document | Key content |
|---|----------|-------------|
| 1 | INDEX.md | Directory index, boundaries, documentation-only disclaimer |
| 2 | DESKTOP_ARCHITECTURE.md | Desktop shell, trust boundaries, integration with Phases 02–11, 20 product invariants |
| 3 | GUI_FRAMEWORK_FEASIBILITY.md | Tauri, Slint, egui, WinUI 3, Windows App SDK, WebView2 evaluation |
| 4 | INFORMATION_ARCHITECTURE.md | Navigation hierarchy, responsive layouts, keyboard navigation, empty states |
| 5 | DASHBOARD.md | Main dashboard, state definitions, background polling limits |
| 6 | CONVERSATION_INTERFACE.md | Streaming, Markdown, tool indicators, citations, error recovery |
| 7 | VOICE_INTERFACE.md | Wake-word, push-to-talk, listening indicator, EN/HI/BN |
| 8 | SYSTEM_TRAY.md | Tray menu, minimize/close/exit semantics, background process |
| 9 | COMMAND_LAUNCHER.md | Global command palette, keyboard shortcut, Phase 10 hotkey integration |
| 10 | AUTOMATION_DASHBOARD.md | Task states, cancellation semantics, approval requests, execution logs |
| 11 | CODING_WORKSPACE.md | Repository selection, diff review, test results, checkpoints, rollback |
| 12 | RESEARCH_WORKSPACE.md | Research sessions, sources, citations, UNVERIFIED labels |
| 13 | MEMORY_EXPLORER.md | Searchable memory, provenance, health memory isolation |
| 14 | CONNECTOR_MANAGEMENT.md | Connectors, accounts, permissions, token expiration, revocation |
| 15 | MODEL_MANAGEMENT.md | Local models, cloud providers, 4 GB constraint, UNBENCHMARKED |
| 16 | PRIVACY_PERMISSION_CENTER.md | Permission categories, lifecycle, reuse of policy engines |
| 17 | NOTIFICATION_CENTER.md | Notification types, locked-screen protection, priorities |
| 18 | SETTINGS.md | Settings categories, persistence, migration, rollback |
| 19 | ONBOARDING.md | 10-step onboarding, no silent permission grants |
| 20 | ACCOUNT_IDENTITY.md | Local profile, optional cloud identity, reauthentication |
| 21 | APPLICATION_LIFECYCLE.md | Lifecycle states, background service ownership, Windows integration |
| 22 | INSTALLATION_PACKAGING.md | MSIX, MSI, WiX, portable; admin requirements, signing |
| 23 | UPDATE_ARCHITECTURE.md | Update flow, signed artifacts, user consent, rollback |
| 24 | BACKUP_RESTORE_UNINSTALL.md | Backup, restore verification, encrypted vault, uninstall choices |
| 25 | CRASH_DIAGNOSTICS.md | Crash detection, diagnostic bundles, privacy redaction |
| 26 | ACCESSIBILITY.md | Keyboard, screen readers, high contrast, WCAG guidance |
| 27 | PERFORMANCE_PROFILES.md | 4 GB/8 GB/16 GB+ profiles, future benchmarks, UNBENCHMARKED |
| 28 | UI_SECURITY.md | UI security threat model, threats mapped to controls |
| 29 | USER_JOURNEYS.md | 32 required user journeys with acceptance criteria |
| 30 | TECHNOLOGY_FEASIBILITY.md | Desktop technology evaluations; all claims UNVERIFIED |
| 31 | REQUIREMENTS_TRACEABILITY.md | MITRA-DESKTOP*, MITRA-GUI*, etc. traceability matrix |
| 32 | IMPLEMENTATION_CONTRACT.md | Proposed Rust module boundaries, IPC contracts, UI state model |

### Architecture decision records (15)

All under `docs/decisions/`:

- ADR-0138: GUI Framework Selection
- ADR-0139: Desktop Shell Architecture
- ADR-0140: Local IPC Design
- ADR-0141: System Tray Design
- ADR-0142: Command Launcher Design
- ADR-0143: Conversation Rendering Design
- ADR-0144: Voice UI Design
- ADR-0145: Permission Center Design
- ADR-0146: Onboarding Design
- ADR-0147: Model Management Design
- ADR-0148: Installer Format Selection
- ADR-0149: Update Security Design
- ADR-0150: Application Lifecycle Design
- ADR-0151: Accessibility Design
- ADR-0152: Low-Memory UI Design

### Archify visual artifacts (13)

All under `docs/architecture/visuals/phase-12/`:

1. Desktop architecture
2. Navigation and modules
3. Conversation and voice
4. System tray
5. Automation dashboard
6. Coding workspace
7. Privacy and permissions
8. Installer architecture
9. Update lifecycle
10. Application lifecycle
11. Resource-aware UI
12. UI security
13. User journeys

**HTML generation BLOCKED**: all `node` commands beyond `node --version` are denied by the bash safety classifier; Archify `.html` artifacts cannot be generated in this phase.

### Index and roadmap updates

- `docs/INDEX.md` — Phase 12 paragraph added
- `docs/decisions/INDEX.md` — ADR-0138 through ADR-0152 rows added
- `docs/roadmap/CURRENT_PHASE.md` — Phase 12 completion paragraph added
- `docs/roadmap/PHASE_12.md` — this file
- `docs/handovers/PHASE_12_HANDOVER.md` — Phase 12 handover
- `docs/architecture/desktop/INDEX.md` — Desktop docs directory index

## Acceptance criteria

| # | Criterion | Expected result | Status |
|---|-----------|-----------------|--------|
| 1 | All 32 desktop architecture documents exist | 32 docs under `docs/architecture/desktop/` with documentation-only disclaimers | PASS |
| 2 | ADR-0138 through ADR-0152 created | 15 ADRs under `docs/decisions/` with PROPOSED status | PASS |
| 3 | All 13 Archify JSON specs exist | 13 JSON specs under `docs/architecture/visuals/phase-12/` | PASS |
| 4 | Archify HTML generation | `.html` artifacts + receipts generated | BLOCKED (node command denial) |
| 5 | Mermaid CLI validation | All Phase 12 Mermaid diagrams valid via mermaid-cli | BLOCKED (node command denial; manually reviewed only) |
| 6 | Indexes updated for Phase 12 | `docs/INDEX.md`, `docs/decisions/INDEX.md`, `docs/roadmap/CURRENT_PHASE.md`, `docs/architecture/desktop/INDEX.md` | PASS |
| 7 | Graphify refresh | Graphify graph updated for Phase 12 | BLOCKED (graphify CLI not invocable) |
| 8 | PHASE_12_HANDOVER.md created | Phase 12 handover document | PASS |
| 9 | Final validation report with GO/NO-GO | Phase 12 acceptance determination | PASS |
| 10 | Documentation-only boundary — no Rust/Cargo changes | No Rust source, Cargo changes, crates, or runtime dependencies added | PASS |
| 11 | Resource budgets UNBENCHMARKED; compatibility claims UNVERIFIED | All budgets marked UNBENCHMARKED, all compatibility UNVERIFIED | PASS |

**FINAL ACCEPTANCE GATE: PARTIAL** — documentation deliverables complete; mandatory validation blocked (Archify HTML, Mermaid CLI, Graphify). No commit or push made. Phase 12 remains documentation-only pending owner authorization for implementation.

## Dependencies

- Phase 02: core runtime architecture (task lifecycle, cancellation, event model, permission gate, audit)
- Phase 03: AI intelligence architecture (model gateway, structured outputs, quota management)
- Phase 04: memory architecture (restricted medical memory domain)
- Phase 05: voice architecture (multilingual EN/HI/BN)
- Phase 06: connectors architecture (calendar, OAuth, MCP trust boundaries)
- Phase 07: research architecture (source provenance, citation verification)
- Phase 08: automation architecture (scheduling, human approvals, notification delivery)
- Phase 09: coding agent architecture (workspace authorization, diff review)
- Phase 10: Windows security model (UAC, ACL, integrity levels, hotkey permissions)
- Phase 11: Mitra Health subsystem (isolated, disabled until separately authorized; PARTIAL, inherited blockers)

## Open decisions

- GUI framework final selection (Native Win32/windows-rs PROPOSED, unverified)
- Installer format final selection (MSIX PROPOSED, unverified)
- All performance benchmarks UNBENCHMARKED
- All compatibility claims UNVERIFIED
- Accessibility compliance untested

## Next phase

No next phase defined. Phase 12 remains documentation-only pending owner authorization for implementation. Do not start Phase 13.

## Cross-references

- [Phase 12 Desktop Architecture Index](../architecture/desktop/INDEX.md)
- [Phase 12 ADRs](../decisions/INDEX.md) — ADR-0138 through ADR-0152
- [Phase 12 Visual Index](../architecture/visuals/phase-12/INDEX.md)
- [Phase 12 Handover](../handovers/PHASE_12_HANDOVER.md)
- [Phase 11 Handover](../handovers/PHASE_11_HANDOVER.md) — PARTIAL, inherited blockers
- [Phase 11 Validation Report](../handovers/PHASE_11_VALIDATION_REPORT.md)
- [Engineering constitution](../../AGENTS.md) — invariants and boundaries
