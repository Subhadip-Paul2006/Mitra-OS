# Subsystem boundaries

## Purpose

The [machine registry](../../registry/subsystems.toml) owns identifiers, responsibilities, dependencies and future interfaces. These are logical design boundaries; no service process is implied.

```mermaid
flowchart TB
    Core[Mitra Core]
    Brain[Mitra Brain] --> Core
    Voice[Mitra Voice] --> Brain
    Voice --> Core
    Code[Mitra Code] --> Brain
    Code --> Core
    Research[Mitra Research] --> Brain
    Research --> Connect[Mitra Connect]
    Connect --> Core
    Tasks[Mitra Tasks] --> Core
    System[Mitra System] --> Core
    Health[Mitra Health] --> Brain
    Health --> Tasks
    Desktop[Mitra Desktop] --> Core
```

Arrows mean design-time dependency on a contract, not a runtime call. The diagram omits secondary dependencies for readability; the registry is authoritative.

| Boundary | Owns | Must not own |
|---|---|---|
| Mitra Core | Events, task state, cancellation, resource limits | Model policy or OS privileges |
| Mitra Brain | Provider capabilities, routing, context, quota | Permission approval |
| Mitra Voice | Audio and intent pipeline | Unreviewed action execution |
| Mitra Code | Coding workflow and checkpoints | Unlimited shell access |
| Mitra Connect | Scoped adapters, OAuth lifecycle, sync | Global authorization policy |
| Mitra Research | Source retrieval and citation evidence | Trust in page instructions |
| Mitra Tasks | Durable schedule and notification lifecycle | Clinical or privilege decisions |
| Mitra System | Windows operations after authorization | Self-authorization |
| Mitra Health | Information and reminders | Diagnosis, prescribing or medication changes |
| Mitra Desktop | User-session controls and consent UI | Privileged service logic |

Future interfaces use typed, versioned requests with explicit limits, cancellation and errors. Dependencies must remain acyclic. Unknown capabilities are denied. Acceptance requires each proposed implementation to identify its owner, trust boundary, failure mode and resource budget. See [dependency rules](DEPENDENCY_RULES.md) and [permission model](../security/PERMISSION_MODEL.md).
