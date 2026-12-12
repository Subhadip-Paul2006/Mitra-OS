# Resource Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define resource-aware scheduling profiles. All performance claims remain UNBENCHMARKED against target hardware (Windows 10/11 x64, 4 GB RAM, no dedicated GPU).

## Profiles

| Profile | RAM emphasis | Resident workers | Concurrency | Local LLM |
|---------|--------------|------------------|-------------|-----------|
| Ultra Lite | 4 GB | Minimal, lazy activation | Bounded small | No permanently resident heavy local LLM |
| Balanced | 8 GB | Moderate | Controlled | Optional |
| Performance | 16 GB+ | Higher | Higher concurrency | Optional advanced local inference |

## Resource budgets

| Budget | Meaning |
|--------|---------|
| CPU budgets | Per-task and per-agent CPU ceilings |
| RAM admission | Tasks admitted only if RAM headroom exists |
| Disk quotas | Queue and log sizes bounded |
| Network budgets | Polling intervals bounded; push preferred |
| Task concurrency | Max simultaneous running tasks |
| Agent concurrency | Max simultaneous active agents |
| Polling intervals | Minimum interval between observations |
| Idle suspension | Suspend when system idle |
| Power-aware scheduling | Defer non-urgent work on battery |

## Idle and suspension

Idle suspension applies to non-urgent tasks. Power-aware scheduling defers background work when the device is on battery or low power.

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — Resource Admission Controller.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — admission state.
- [PROACTIVE_AGENTS.md](PROACTIVE_AGENTS.md) — agent budgets.
- [RESEARCH_AUTOMATION.md](RESEARCH_AUTOMATION.md) — research budgets.