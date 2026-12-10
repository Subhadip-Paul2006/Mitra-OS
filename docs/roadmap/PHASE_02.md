# Phase 02 — Core runtime design

**Execution mode:** Documentation only. **Status:** PASS for documentation; implementation remains unauthorized. The [runtime index](../architecture/runtime/INDEX.md) owns the contracts for Core bootstrap, typed event routing, task orchestration, lifecycle, cancellation, resources, Windows/IPC, configuration, registry, persistence, offline operation, security and observability. [Eight scenarios](../architecture/runtime/EXECUTION_SCENARIOS.md) exercise the intended boundaries. [Traceability](../requirements/PHASE_02_TRACEABILITY.md) maps future tests.

No Rust source, Cargo dependency, crate or application feature is part of this phase. Proposed technology decisions in [ADRs](../decisions/INDEX.md) require authorized prototype and target-device evidence. Phase 03, if directed, remains documentation-only and addresses AI intelligence, multi-model gateway, free-tier routing and context management. See [handover](../handovers/PHASE_02_HANDOVER.md).
