# Resource Management

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or coding-agent runtime behavior is changed by these documents. All components are UNIMPLEMENTED.

## Purpose

Define resource budgets for coding sessions on the target platform: Windows 10/11 x64 with 4 GB RAM and no dedicated GPU. Cover CPU, memory, disk, command execution time, token usage, loop iterations, concurrent sessions, build time, test time, and concurrent tool calls. Include budget exhaustion handling: graceful degradation, user notification, stop conditions, and fallback. No resource budget evasion. No paid fallback.

## Resource profiles

| Profile | RAM | CPU | Disk | Concurrent sessions | Tool timeouts | Loop iterations | Notes |
|---------|-----|-----|------|---------------------|---------------|-----------------|-------|
| Ultra Lite | 4 GB | 1–2 cores | 1 GB | 1 | 30 s | 3 | Target platform baseline |
| Balanced | 8 GB | 2–4 cores | 5 GB | 2 | 60 s | 5 | Development workstation |
| Performance | 16 GB+ | 4+ cores | 10 GB+ | 4 | 120 s | 10 | High-end workstation |

## Budget categories

| Category | Ultra Lite | Balanced | Performance | Exhaustion behavior |
|----------|------------|----------|-------------|---------------------|
| Memory per session | 512 MB | 1 GB | 2 GB | Pause session, notify user |
| Command execution time | 30 s | 60 s | 120 s | Kill command, report timeout |
| Loop iterations | 3 | 5 | 8 | Stop, escalate to user |
| Concurrent tool calls | 2 | 4 | 8 | Queue additional calls |
| Token budget per session | 50K | 200K | 500K | Stop generation, notify user |
| Disk per session | 500 MB | 2 GB | 5 GB | Fail writes, notify user |

## Enforcement

- Resource profiles enforced at session start.
- Budgets tracked during execution.
- Exhaustion: graceful degradation, user notification, stop conditions, fallback.
- No automatic paid resource purchase to bypass budget.
- No quota evasion.

## Windows 4 GB RAM considerations

- Memory-mapped files used sparingly.
- Large repositories indexed incrementally.
- Symbol indexes kept compact.
- Session checkpoints bounded in size.
- Background tasks throttled on low memory.

## Cross-references

- [CODING_ARCHITECTURE.md](CODING_ARCHITECTURE.md) — unified subsystem.
- [COMMAND_EXECUTION.md](COMMAND_EXECUTION.md) — command timeouts and resource limits.
- [LOOP_ENGINEERING.md](LOOP_ENGINEERING.md) — loop iteration budgets.
- [CONTEXT_ENGINEERING.md](CONTEXT_ENGINEERING.md) — token budgets.
- AGENTS.md — target platform invariants (4 GB RAM, no dedicated GPU).

## Documentation-only boundary

No resource manager exists. No resource budgets, enforcement, or exhaustion handling is implemented. All concepts are proposed contracts inside Markdown only.
