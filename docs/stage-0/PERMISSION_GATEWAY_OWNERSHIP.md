# Permission Gateway Ownership Reconciliation — Loop D

**Status: Stage 0 finding — proposed ownership assignment, documentation only.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, CLI, or runtime behavior is changed by this document. The permission gate itself is UNIMPLEMENTED.

## Purpose

Assign one unambiguous owner to the permission gateway and its approval decision, close contradiction CP-03 (permission approval owner unassigned in SUBSYSTEM_BOUNDARIES.md), and document the fail-closed consent/receipt/audit contract that Stage 1 must implement.

## Source specifications reviewed

| Document | Phase | Subsystem | Relevant content |
|---|---|---|---|
| docs/security/PERMISSION_MODEL.md | — | Security | Deterministic fail-closed gate; receipt-based consent; LLM cannot approve itself; unknown policy denies; redacted audit record |
| docs/architecture/SUBSYSTEM_BOUNDARIES.md | — | Architecture | Boundary table: Mitra Brain "must not own: Permission approval"; CP-03 flags permission approval owner as unassigned |
| docs/architecture/automation/AUTOMATION_ARCHITECTURE.md | 08 | Mitra Automate | Permission Gateway boundary: Mitra Core; "final authority for consequential actions; no model may bypass it" |
| docs/architecture/automation/TASK_LIFECYCLE.md | 08 | Mitra Automate | Execution Coordinator calls Permission Gateway for consequential actions at execution time |
| ADR-0037 / ADR-0061 / ADR-0068 / ADR-0069 / ADR-0074 / ADR-0075 / ADR-0117 | 03–12 | Various | Permission gateway mediation for model tool calls, voice commands, connectors, MCP tools, connector replay, system operations |
| ADR-0107 | 12 | Core | Emergency Stop Controller (Mitra Core): prevents new work, cancels eligible active work, durable state, explicit user restart |

## Contradiction CP-03: what conflicts

SUBSYSTEM_BOUNDARIES.md assigns every subsystem an "owns" and "must not own" set, but no boundary owns permission approval:

- Mitra Brain: **must not own** permission approval.
- Mitra Core: owns events, task state, cancellation, resource limits; must not own model policy or OS privileges — silent on the permission gate.
- Mitra Desktop: owns user-session controls and consent UI — the UI surfaces approvals, but does not decide them.

AUTOMATION_ARCHITECTURE.md and PERMISSION_MODEL.md describe the Permission Gateway as authoritative and independent, but name no owning subsystem. Result: approval logic has no owner, fail-closed behavior is undocumented in boundary terms, and audit-log ownership is undefined.

## Reconciliation decision

**Owner: the Permission Gateway component inside Mitra Core.**

Rationale:
- AUTOMATION_ARCHITECTURE.md already places the Permission Gateway on the Mitra Core boundary and calls it "the final authority for consequential actions; no model may bypass it."
- PERMISSION_MODEL.md defines the gate as deterministic, independent, fail-closed, with the LLM unable to approve itself — a Core runtime concern, not a Brain, Voice, or Desktop concern.
- Assigning it to Core does not conflict with SUBSYSTEM_BOUNDARIES.md: Core's "must not own: model policy or OS privileges" constrains model policy and OS privilege grants, not the permission gate itself; Brain's "must not own permission approval" is respected because approval is decided by the Core gate, with Desktop providing only the consent UI.

### Responsibilities of the owner (Mitra Core — Permission Gateway)

| Responsibility | Contract |
|---|---|
| Decision | Deterministic gate checks actor, capability, target, expiry, and consent receipt; unknown policy denies (fail-closed) |
| Consent | Receipt-based scoped consent; consent cannot be reused for a different target; read-only local metadata may be pre-authorized |
| Recheck at execution time | Gate rechecks after Windows junction/reparse path resolution, token scope and destination, and whether authorization still applies |
| Consequential actions requiring authorization | File mutation, message send, network disclosure, process execution, Windows control and elevation |
| Never autonomous | Health changes and paid actions |
| LLM self-authorization | Prohibited; no model, prompt, or tool may bypass or approve its own gate |
| Audit | Redacted outcome record for every decision (allow and deny) |
| Emergency stop | Integrated with Emergency Stop Controller (ADR-0107, Core): new work prevented, eligible active work cancelled, durable state persisted, explicit user restart required |

### What other subsystems own (not the gateway)

| Subsystem | Owns |
|---|---|
| Mitra Desktop | Consent UI: prompts, indicators, approval/denial affordances; user-session controls |
| Mitra Brain | Provider capabilities, routing, context, quota — never the approval decision |
| Mitra System | Windows operations after authorization — never self-authorization |
| Mitra Connect | Scoped adapters, OAuth lifecycle — never global authorization policy |
| Mitra Voice | Audio and intent pipeline — unreviewed action execution prohibited |
| Mitra Code | Coding workflow and checkpoints — unlimited shell access prohibited |

### Fail-closed behavior (owner-enforced)

1. Unknown capability, scope, origin, or outcome → deny, audited with reason.
2. Missing or expired consent receipt → deny.
3. Consent presented for a different target than issued → deny.
4. Gate recheck fails at execution time (path resolves differently, token scope changed, authorization expired) → stop eligible work, audited.
5. Emergency stop active → prevent new work and cancel eligible active work.

## Unresolved after reconciliation (open decisions, Stage 1)

- Exact receipt format, binding (actor/capability/target/expiry), and storage (SQLite via Phase 04 memory; unimplemented).
- Approval levels (0–4) referenced by AUTOMATION_ARCHITECTURE.md are defined in HUMAN_APPROVALS.md but not yet mapped to gate decisions.
- Replay-attack detection for receipts (acceptance test required by PERMISSION_MODEL.md before implementation).
- Audit redaction rules and retention policy.
- Whether the gate runs in-process in the Core worker or as an isolated host process (deferred under 4 GB constraints per ADR-0069).

## Verification status

UNVERIFIED — documentation only. No gate code exists; acceptance requires denied-path, replay, expiry, alternate-tool, and audit-redaction tests (PERMISSION_MODEL.md) before implementation.

## Cross-references

- docs/security/PERMISSION_MODEL.md — gate decision boundary
- docs/security/THREAT_MODEL.md — threat model referenced by PERMISSION_MODEL.md
- docs/security/DATA_PRIVACY.md — data privacy referenced by PERMISSION_MODEL.md
- docs/architecture/SUBSYSTEM_BOUNDARIES.md — boundary table (CP-03 source)
- docs/architecture/automation/AUTOMATION_ARCHITECTURE.md — Permission Gateway boundary and trust boundaries
- ADR-0107 — Emergency Stop Controller
