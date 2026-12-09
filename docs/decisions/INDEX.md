# Architecture decisions

All decisions remain **PROPOSED** until an authorized implementation and target-device validation. [ADR-0001 through ADR-0015](ADR-0001.md) are the Phase 01 foundation series; [Phase 02](../architecture/runtime/INDEX.md) adds:

| Decision | ADR |
|---|---|
| Async executor | [0016](ADR-0016.md) |
| Event routing | [0017](ADR-0017.md) |
| Task admission | [0018](ADR-0018.md) |
| Lifecycle and attempts | [0019](ADR-0019.md) |
| Cancellation | [0020](ADR-0020.md) |
| Adaptive resources | [0021](ADR-0021.md) |
| Windows topology | [0022](ADR-0022.md) |
| IPC | [0023](ADR-0023.md) |
| Configuration | [0024](ADR-0024.md) |
| Subsystem registration | [0025](ADR-0025.md) |
| Durable recovery | [0026](ADR-0026.md) |
| Authorization | [0027](ADR-0027.md) |

ADR-0005 already proposes SQLite as a candidate; ADR-0026 adds the external-effect recovery contract without superseding that storage choice. The [requirements matrix](../requirements/PHASE_02_TRACEABILITY.md) maps the future evidence needed.
