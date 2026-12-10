# Proposed user journeys

## Offline reminder

```mermaid
journey
    title Set and receive an offline reminder
    section Create
      Enter reminder: 5: Owner
      Confirm local schedule: 5: Owner
    section Wait
      Persist and wait offline: 4: Mitra Tasks
    section Deliver
      Show notification: 5: Mitra Desktop
      Cancel or complete: 5: Owner
```

This journey is a design intent, not a tested product flow. It requires local persistence, a deterministic scheduler and missed-run recovery. It must remain available when model providers or the network are unavailable.

## Consequential system action

An owner asks for a Windows operation; Mitra Core identifies the requested capability, the independent permission gate checks scope and target, and Mitra System executes only after authorization. The owner can cancel before or during eligible work. A denial returns a clear reason without side effects. See [system architecture](SYSTEM_ARCHITECTURE.md) and [permission model](../security/PERMISSION_MODEL.md).
