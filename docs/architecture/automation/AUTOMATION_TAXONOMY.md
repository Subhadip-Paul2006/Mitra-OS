# Automation Taxonomy

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define automation classes for Mitra Automate. Each class specifies authorization requirements, trigger semantics, execution scope, persistence, offline capability, risk level, resource budget, notification behavior, cancellation, and failure recovery.

## Automation classes

### 1. One-time scheduled task

**Example**: remind me tomorrow at 9 AM.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User creates the task; explicit time and message |
| Trigger semantics | Time trigger at scheduled datetime |
| Execution scope | Single execution; local notification |
| Persistence | Durable record in SQLite; removed after completion or expiry |
| Offline capability | Local reminder works offline; external actions require network |
| Risk level | Level 0 (deterministic local read/notification) |
| Resource budget | Minimal; single notification payload |
| Notification behavior | Desktop/tray/voice notification at trigger time |
| Cancellation | User can cancel before execution |
| Failure recovery | Missed-run policy: skip or run once on resume |

### 2. Recurring scheduled task

**Example**: remind me every Monday at 9 AM.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User creates recurrence; explicit schedule and message |
| Trigger semantics | Recurrence rule; fixed interval or calendar-based |
| Execution scope | Repeated executions; each instance independently persisted |
| Persistence | Durable schedule record; per-instance execution records |
| Offline capability | Local reminders offline; missed instances queued on resume |
| Risk level | Level 0–1 depending on external action involvement |
| Resource budget | Bounded per-instance; queue depth limited |
| Notification behavior | Notification at each trigger; deduplicated if backlog |
| Cancellation | User can cancel the recurrence or individual instances |
| Failure recovery | Missed-run: skip, catch-up within bounded window, or confirm |

### 3. Event-triggered automation

**Example**: notify me when a calendar event changes.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User subscribes to connector event; connector credentials available |
| Trigger semantics | Connector event admission; event identity and source |
| Execution scope | Reaction to external event; bounded side effects |
| Persistence | Trigger subscription record; event log |
| Offline capability | Events queued during disconnect; processed on reconnection |
| Risk level | Level 1–2 depending on action type |
| Resource budget | Polling interval bounded; push preferred when available |
| Notification behavior | Notification on event match |
| Cancellation | User can revoke subscription |
| Failure recovery | Connector retry with backoff; duplicate event suppression |

### 4. Conditional automation

**Example**: notify me when a monitored item becomes available.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User defines condition; authorized data source access |
| Trigger semantics | Condition evaluation on data change or poll |
| Execution scope | Check condition; notify if true |
| Persistence | Condition definition; last-evaluated state |
| Offline capability | Local data conditions work offline; remote conditions require network |
| Risk level | Level 1 (read-only monitoring) |
| Resource budget | Bounded polling; cache-aware |
| Notification behavior | Notification when condition becomes true |
| Cancellation | User can remove condition |
| Failure recovery | Condition re-evaluated on data refresh |

### 5. Multi-step workflow

**Example**: collect sources, summarize them, prepare a report and request approval before sharing.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User defines workflow; approval for external sharing |
| Trigger semantics | Time, event, or manual trigger |
| Execution scope | Sequential/parallel steps with checkpoints |
| Persistence | Workflow instance record; per-step state |
| Offline capability | Local steps work offline; external steps require network |
| Risk level | Level 2–3 depending on external actions |
| Resource budget | Per-step budget; workflow-level concurrency limit |
| Notification behavior | Notification on completion or approval request |
| Cancellation | User can cancel workflow; in-flight steps aborted |
| Failure recovery | Checkpoint resume; compensation where possible |

### 6. Proactive recommendation

**Example**: suggest preparing for an upcoming meeting.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User enables agent profile; authorized context access |
| Trigger semantics | Periodic observation; condition evaluation |
| Execution scope | Observe, interpret, recommend — never auto-execute |
| Persistence | Agent profile; observation log; recommendation history |
| Offline capability | Local context observation offline; remote context requires network |
| Risk level | Level 0 (suggestion only; no auto-execution) |
| Resource budget | Bounded observation frequency; cache-preferred |
| Notification behavior | Suggestion notification; user may dismiss or act |
| Cancellation | User can pause or remove agent |
| Failure recovery | Observation resumes on next cycle |

### 7. Background research

**Example**: periodically review authorized sources and report meaningful changes.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User authorizes sources; research budget set |
| Trigger semantics | Time trigger or change detection |
| Execution scope | Retrieve, extract, validate, summarize |
| Persistence | Research task record; evidence store entries |
| Offline capability | Cached sources usable offline; fresh retrieval requires network |
| Risk level | Level 1 (read-only research) |
| Resource budget | Research budget (queries, time, tokens) |
| Notification behavior | Summary notification on meaningful change |
| Cancellation | User can cancel research task |
| Failure recovery | Checkpoint resume; partial report on budget exhaustion |

### 8. User-defined agent

**Example**: a dedicated job-search assistant with bounded permissions.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | User defines agent identity, allowed tools, data sources, budget |
| Trigger semantics | Scheduled or event-driven observation |
| Execution scope | Observe → interpret → recommend → await authorization → execute |
| Persistence | Agent definition; memory scope; audit history |
| Offline capability | Local tools and data offline; external tools require network |
| Risk level | Level 2–3 depending on allowed tools |
| Resource budget | Agent-level CPU, RAM, concurrency, token budget |
| Notification behavior | Progress and action notifications |
| Cancellation | User can pause or revoke agent |
| Failure recovery | Agent restart from checkpoint; budget reset on cycle |

### 9. System-triggered maintenance

**Example**: notify the user when local storage crosses a configured threshold.

| Attribute | Specification |
|-----------|---------------|
| Authorization requirements | System-defined; user-configurable thresholds |
| Trigger semantics | System event or resource threshold |
| Execution scope | Check threshold; notify user |
| Persistence | Threshold configuration; last-check state |
| Offline capability | Local resource checks work offline |
| Risk level | Level 0 (information only) |
| Resource budget | Minimal; infrequent polling |
| Notification behavior | Notification when threshold crossed |
| Cancellation | User can disable system maintenance |
| Failure recovery | Re-check on next cycle |

## Authorization basis

Every automation class requires a valid authorization basis:

- **User-created**: explicit user intent captured at creation time.
- **System-defined**: built-in system maintenance; user-configurable but not user-creatable.
- **Connector-authorized**: user has granted connector credentials and scoped permissions.

Suggestions are not automatically executable commands. A model recommendation must not become an authorized action without explicit approval.

## Risk levels

| Level | Meaning | Approval required |
|-------|---------|-------------------|
| Level 0 | Deterministic local read or notification | None (standing user permission) |
| Level 1 | Low-risk reversible action | Standing authorization or explicit approval |
| Level 2 | External write | Appropriate approval or narrowly scoped standing authorization |
| Level 3 | High-impact or irreversible action | Fresh explicit confirmation |
| Level 4 | Prohibited or unsupported action | Must not execute |

## Cross-references

- [AUTOMATION_ARCHITECTURE.md](AUTOMATION_ARCHITECTURE.md) — unified subsystem.
- [TASK_LIFECYCLE.md](TASK_LIFECYCLE.md) — task states and transitions.
- [HUMAN_APPROVALS.md](HUMAN_APPROVALS.md) — approval levels and policy.
- [TRIGGER_ENGINE.md](TRIGGER_ENGINE.md) — trigger admission semantics.
- [RESOURCE_MANAGEMENT.md](RESOURCE_MANAGEMENT.md) — resource budgets per profile.
- [SECURITY_AND_THREATS.md](SECURITY_AND_THREATS.md) — threat model.