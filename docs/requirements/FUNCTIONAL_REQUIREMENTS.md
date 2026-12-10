# Functional requirements

Future capabilities: background assistant; custom wake words; English, Hindi and Bengali voice; offline STT/TTS; cancellable voice tasks; coding CLI; skills and agents; local/cloud models; memory; schedules; connectors; Windows control; offline notes/calendar; cited research; notifications; and information-only medical assistance. Each external or consequential action requires non-LLM authorization. The existing `mitra` CLI exposes only version and foundation-status.

| Capability group | Proposed owner |
|---|---|
| Events, state, cancellation | Mitra Core |
| Model routing and memory | Mitra Brain |
| Speech and intent | Mitra Voice |
| Autonomous coding workflow | Mitra Code |
| External capabilities and sync | Mitra Connect |
| Cited retrieval and browser research | Mitra Research |
| Schedules and notifications | Mitra Tasks |
| Windows operations | Mitra System |
| Medical information and reminders | Mitra Health |
| User-session controls | Mitra Desktop |

These are requirements and ownership proposals, not implemented features. See [subsystem boundaries](../architecture/SUBSYSTEM_BOUNDARIES.md) and [documentation-phase acceptance](DOCUMENTATION_PHASE_ACCEPTANCE.md).
