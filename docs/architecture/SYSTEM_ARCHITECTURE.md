# System architecture

## Purpose and scope

This is the proposed logical architecture of Mitra OS, a Windows user-session agent. It describes future responsibilities, not running services. The existing repository contains only a minimal Rust library and CLI. The proposed repository identifier is `mitra-os`; the proposed command is `mitra`.

## Overview

```mermaid
flowchart LR
    Owner[Owner] --> Desktop[Mitra Desktop]
    Desktop --> Core[Mitra Core]
    Voice[Mitra Voice] --> Core
    Code[Mitra Code] --> Core
    Core --> Tasks[Mitra Tasks]
    Core --> Brain[Mitra Brain]
    Core --> Research[Mitra Research]
    Core --> Gate{Permission gate}
    Gate --> System[Mitra System]
    Gate --> Connect[Mitra Connect]
    Tasks --> Store[(Local state)]
    Brain --> Provider[Optional model provider]
    Connect --> Service[Optional external service]
    Health[Mitra Health] --> Core
```

The [interactive Archify overview](visuals/mitra-overview.html) shows the main control path. Its [editable source](visuals/mitra-overview.architecture.json) is a design artifact, not evidence of implemented runtime behavior.

## Responsibilities and flow

Mitra Core owns typed events, lifecycle and cancellation. Mitra Desktop and Mitra Voice accept user intent; Mitra Code accepts authorized coding jobs. Mitra Core routes deterministic work to Mitra Tasks or Mitra System. Mitra Brain and Mitra Research are optional paths that must obey privacy, quota and evidence policies. Mitra Connect mediates scoped external services. Mitra Health remains information-only. The permission gate makes the final consequential-action decision outside any model.

## Boundaries and choices

The default execution boundary is the ordinary Windows user session. An optional privileged helper is a separate, future process and cannot be called without explicit authorization. Local state is proposed as SQLite; provider and connector APIs stay replaceable. All such choices remain PROPOSED in the [ADRs](../decisions/ADR-0001.md) and [technology matrix](TECHNOLOGY_VALIDATION_MATRIX.md).

## Failure, resources and acceptance

Queues, retries, worker counts and payloads must be bounded. Failure or unknown authorization denies an action; cancellation reaches child work. Optional network components fail without disabling basic offline commands. Documentation acceptance requires a coherent subsystem registry, no dependency cycles and a threat review. A measured 4 GB Windows prototype is required later for production acceptance, after the owner authorizes implementation. See [Phase 02 runtime contracts](runtime/INDEX.md), [boundaries](SUBSYSTEM_BOUNDARIES.md), [event model](EVENT_AND_TASK_MODEL.md), [resource budgets](../performance/RESOURCE_BUDGETS.md) and [threat model](../security/THREAT_MODEL.md).
