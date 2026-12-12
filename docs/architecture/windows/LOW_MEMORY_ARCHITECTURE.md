# Low-Memory Architecture

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or memory management implementation is introduced by this document.

## Purpose

Design low-memory architecture for Mitra System on Windows target platforms. Define profiles for Ultra Lite (4 GB RAM), Balanced (8 GB RAM), and Performance (16 GB+ RAM). Specify future measurable budgets for idle RAM, active RAM, startup time, CPU usage, disk usage, background network usage, process count, and shutdown latency.

Do not invent achieved performance numbers. Mark all budgets UNBENCHMARKED.

## Resource profiles

| Profile | RAM | CPU | Concurrent components | Idle RAM budget | Active RAM budget | Startup time budget | Process count budget |
|---------|-----|-----|----------------------|-----------------|-------------------|---------------------|---------------------|
| Ultra Lite | 4 GB | 1–2 cores | 1 | 256 MB | 512 MB | 10 s | 3 |
| Balanced | 8 GB | 2–4 cores | 2 | 512 MB | 1 GB | 5 s | 6 |
| Performance | 16 GB+ | 4+ cores | 4 | 1 GB | 2 GB | 3 s | 12 |

All budgets UNBENCHMARKED pending target-device validation.

## Ultra Lite (4 GB RAM) — target platform baseline

1. Minimal resident services; only core permission gateway and event router.
2. Lazy component loading: components loaded on demand, not at startup.
3. Restricted background concurrency: max 1 background component.
4. No mandatory heavy local LLM; model routing via Phase 03 gateway only when needed.
5. Bounded caches: small LRU caches with strict size limits.
6. Resource admission: strict budget enforcement; reject operations exceeding budget.
7. Aggressive idle cleanup: caches cleared after idle timeout.

## Balanced (8 GB RAM) — development workstation

1. Moderate concurrency: max 2 background components.
2. Optional local inference: local model only if user authorizes.
3. Larger caches: moderate LRU caches.
4. Controlled background agents: bounded by resource profile.

## Performance (16 GB+) — high-end workstation

1. Higher concurrency: max 4 background components.
2. Optional advanced local models: larger local models if user authorizes.
3. Larger working sets: more caching and buffering.
4. All within resource admission budgets.

## Measurable budgets (future, UNBENCHMARKED)

| Metric | Ultra Lite | Balanced | Performance |
|--------|-----------|----------|-------------|
| Idle RAM | 256 MB | 512 MB | 1 GB |
| Active RAM | 512 MB | 1 GB | 2 GB |
| Startup time | 10 s | 5 s | 3 s |
| CPU usage (idle) | <2% | <3% | <5% |
| Disk usage | 500 MB | 1 GB | 2 GB |
| Background network | 1 KB/s | 2 KB/s | 5 KB/s |
| Process count | 3 | 6 | 12 |
| Shutdown latency | 2 s | 1.5 s | 1 s |

## Memory optimization strategies

1. Lazy initialization: components initialized on first use.
2. Bounded queues: all async queues have maximum size; backpressure applied.
3. Cache TTL: cache entries expire after configured time.
4. Object reuse: buffers and objects pooled where applicable.
5. Memory-mapped files used sparingly (4 GB RAM constraint).
6. Large repositories indexed incrementally (from Phase 04/09).
7. Session checkpoints bounded in size.

## Resource admission

1. Operations rejected if they would exceed memory budget.
2. User notified when budget is approached.
3. Graceful degradation: non-essential components unloaded first.
4. No automatic purchase of additional resources.

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource admission.
- [BACKGROUND_LIFECYCLE.md](BACKGROUND_LIFECYCLE.md) — background component budgets.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — memory-related Windows APIs.
- [AGENTS.md](../../../../AGENTS.md) — 4 GB RAM invariant.

## Documentation-only boundary

No memory manager, resource admission controller, or budget enforcement exists. All budgets are proposed specifications inside Markdown only. All budgets UNBENCHMARKED.