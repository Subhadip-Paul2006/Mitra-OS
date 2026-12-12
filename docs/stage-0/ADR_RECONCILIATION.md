# ADR Reconciliation — Loop F

**Status: Stage 0 finding — proposed reconciliation, documentation only.**
**Execution mode: documentation only.** No ADR is ratified, superseded, or edited by this document. All 152 ADRs remain PROPOSED.

## Purpose

Inventory every architecture decision record, document supersession chains, confirm PROPOSED marking accuracy, and identify ADRs that bear on Loops B–E. This supports contradiction resolution (CP-01, CP-02, CP-03) without changing any decision status.

## Source specifications reviewed

- docs/decisions/INDEX.md — decision index (152 ADRs, ADR-0001 through ADR-0152)
- All files docs/decisions/ADR-0001.md through ADR-0152.md (spot-checked: ADR-0001, ADR-0009, ADR-0018, ADR-0019, ADR-0020, ADR-0095, ADR-0096, ADR-0103, ADR-0107, ADR-0109, ADR-0117, ADR-0118, ADR-0152)

## Inventory

| Fact | Value |
|---|---|
| Total ADRs | 152 (ADR-0001 through ADR-0152; 152 files confirmed on disk) |
| Ratified | 0 |
| Superseded | 0 |
| Status found | All PROPOSED (PROPOSED / proposed) |
| Implementation authorized | None (all execution mode: documentation only) |

INDEX.md states: "All decisions remain PROPOSED until an authorized implementation and target-device validation." No ADR file carries a ratified or superseded status.

## Supersession chains

**None exist.** Every ADR with a `## Supersedes` section (ADR-0109 through ADR-0152 checked) states "None — new policy for …". ADR-0009 through ADR-0108 have no `## Supersedes` section at all.

One refinement chain exists and is already documented in INDEX.md line 145: **ADR-0005** (SQLite as storage candidate) → **ADR-0026** (external-effect recovery contract, does not supersede the storage choice) → **ADR-0043** (refines SQLite as the Phase 04 memory storage engine). This is a refinement, not a supersession; no decision is withdrawn.

## Index accuracy findings

| Finding | Detail |
|---|---|
| ADR-0009 missing from INDEX table | ADR-0009.md ("Offline calendar and scheduler") exists on disk but is not listed in the INDEX.md decision table. The table covers ADR-0016 through ADR-0152 individually and groups ADR-0001 through ADR-0015 as the Phase 01 foundation series without itemizing them. |
| Related-requirements reference may be dangling | INDEX.md line 145 references `docs/requirements/PHASE_02_TRACEABILITY.md`; that path was not verified to exist in Stage 0. Treat as potentially dangling; not corrected here to avoid scope creep. |

## Structural inconsistency

Newer ADRs (e.g., ADR-0107 Emergency Stop, ADR-0152 Low-Memory UI Design) carry `Status: PROPOSED`, an optional `Date`, `Execution mode: documentation only`, and `Verification status: UNVERIFIED …`. Older ADRs (e.g., ADR-0009) are minimal: Status line plus short Context/Decision/Alternatives/Rationale/Consequences/Risks/Validation requirements sections. Both are valid PROPOSED records; no reformat is attempted in Stage 0.

## ADRs relevant to Loops B–E

| ADR | Title | Relevance | Loop |
|---|---|---|---|
| ADR-0018 | Task admission | Phase 02 admission contract | B |
| ADR-0019 | Lifecycle and attempts | Phase 02 state table, CAS authority | B |
| ADR-0020 | Hierarchical cancellation | Phase 02 cancellation contract | B |
| ADR-0095 | Durable scheduling architecture | Hybrid durable scheduler, missed-run policy | C |
| ADR-0096 | Task Lifecycle | Phase 08 16-state lifecycle | B |
| ADR-0103 | Windows background execution | Hybrid wake architecture; user session required | C |
| ADR-0107 | Emergency stop | Global emergency cancellation, Core boundary | D |
| ADR-0117 | Windows security model | Permission Gateway final authority for system operations | D |
| ADR-0118 | Background execution lifecycle on Windows | No Windows services by default; Task Scheduler for scheduled tasks only | C |
| ADR-0119 | Resource management and admission control | Admission budgets (Queued → Admitted) | B/C |
| ADR-0120 | Low-memory architecture for 4 GB RAM | Resource bounds for scheduler and gate workers | C/D |
| ADR-0094 | Documentation-only execution boundary | Stage 0 execution mode itself | All |

## Potentially overlapping ADRs (not reconciled here)

- ADR-0103 (Windows background execution, Automate) and ADR-0118 (Background execution lifecycle on Windows, System) cover the same Windows execution options from different subsystem viewpoints. Loop C's ownership matrix treats them as complementary: ADR-0103 recommends the hybrid wake architecture; ADR-0118 constrains it (no Windows services by default, Task Scheduler for scheduled tasks only).
- ADR-0074 (Connector permission model) and ADR-0075 (MCP trust boundaries) both describe permission-gateway mediation; Loop D assigns the gateway to Core and leaves connector/MCP policy to Connect.

## Decision status after Loop F

No ADR changes status. All 152 ADRs remain **PROPOSED**, none ratified, none superseded. The one refinement chain (0005 → 0026 → 0043) is documented in INDEX.md and left intact. The single index gap (ADR-0009 absent from the table) is reported as a Stage 0 finding; correcting INDEX.md is a documentation correction within Stage 0 scope but is deferred to the final report decision.

## Verification status

UNVERIFIED — documentation only. ADR statuses are claims in Markdown files; no implementation review or ratification has occurred.

## Cross-references

- docs/decisions/INDEX.md — ADR inventory
- docs/registry/subsystems.toml — subsystem registry (10 subsystems, all PLANNED, acyclic)
- docs/stage-0/TASK_LIFECYCLE_RECONCILIATION.md (Loop B)
- docs/stage-0/SCHEDULER_OWNERSHIP.md (Loop C)
- docs/stage-0/PERMISSION_GATEWAY_OWNERSHIP.md (Loop D)
- docs/stage-0/SECRET_MANAGEMENT_OWNERSHIP.md (Loop E)
