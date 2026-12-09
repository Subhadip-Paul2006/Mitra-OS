# Phase 02 runtime architecture

**Status: PROPOSED; documentation only.** This directory owns the future Mitra Core contracts. The [system architecture](../SYSTEM_ARCHITECTURE.md) and [subsystem registry](../../../registry/subsystems.toml) own product boundaries. No component described here is implemented.

| Concern | Contract |
|---|---|
| Bootstrap and supervision | [Core runtime](CORE_RUNTIME.md) |
| Communication | [Event bus](EVENT_BUS.md), [IPC](IPC_PROTOCOL.md) |
| Execution | [Task orchestration](TASK_ORCHESTRATION.md), [lifecycle](TASK_LIFECYCLE.md), [cancellation](CANCELLATION.md) |
| Capacity and platform | [Resources](RESOURCE_MANAGEMENT.md), [Windows processes](WINDOWS_PROCESS_MODEL.md) |
| Inputs and modules | [Configuration](CONFIGURATION.md), [registry](SUBSYSTEM_REGISTRY.md) |
| Resilience | [Persistence and recovery](PERSISTENCE_AND_RECOVERY.md), [degraded mode](OFFLINE_AND_DEGRADED_MODE.md) |
| Control and evidence | [Runtime security](RUNTIME_SECURITY.md), [errors](ERROR_HANDLING.md), [observability](OBSERVABILITY.md) |
| Review | [Eight execution scenarios](EXECUTION_SCENARIOS.md), [future implementation contract](IMPLEMENTATION_CONTRACT.md), [visual index](../visuals/phase-02/INDEX.md) |

The [event and task overview](../EVENT_AND_TASK_MODEL.md) and [runtime overview](../RUNTIME_ARCHITECTURE.md) summarize these contracts. See [Phase 02 requirements](../../requirements/PHASE_02_TRACEABILITY.md) and [handover](../../handovers/PHASE_02_HANDOVER.md).
