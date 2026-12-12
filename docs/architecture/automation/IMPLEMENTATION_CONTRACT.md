# Implementation Contract

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or runtime behavior is changed by these documents.

## Purpose

Define illustrative Rust module boundaries, traits, schemas, and contracts for a future Mitra Automate implementation. These are conceptual sketches inside Markdown only; no modules, traits, crates, or dependencies exist.

## Module boundaries

All modules live under `mitra_automate::` with one-way dependency direction:

```
gateway → registry → scheduler → queue → coordinator → orchestrator → permission → approval → notify → persistence → recovery → audit → emergency_stop
```

Proposed modules:

- `mitra_automate::gateway` — Automation Gateway entry point
- `mitra_automate::registry` — Task and Workflow registries
- `mitra_automate::scheduler` — Durable Scheduler
- `mitra_automate::queue` — bounded Task Queue
- `mitra_automate::coordinator` — Execution Coordinator
- `mitra_automate::orchestrator` — Workflow Orchestrator
- `mitra_automate::trigger` — Trigger Engine
- `mitra_automate::permission` — Permission Gateway
- `mitra_automate::approval` — Approval Manager
- `mitra_automate::notify` — Notification Manager
- `mitra_automate::resource` — Resource Admission Controller
- `mitra_automate::retry` — Retry Manager
- `mitra_automate::persistence` — Task Persistence Adapter (SQLite)
- `mitra_automate::recovery` — Recovery Manager
- `mitra_automate::audit` — Audit and Observability Manager
- `mitra_automate::emergency_stop` — Emergency Stop Controller
- `mitra_automate::agent` — Proactive Agent Supervisor and agents

## Illustrative traits (conceptual only)

```rust
/// Conceptual trait sketches; not implemented.
pub trait AutomationGateway {
    type Error;
    fn submit_request(&self, request: AutomationRequest) -> Result<TaskId, Self::Error>;
}

pub trait TaskRegistry {
    type Error;
    fn create_task(&self, definition: TaskDefinition) -> Result<TaskId, Self::Error>;
    fn transition_state(&self, id: TaskId, state: TaskState) -> Result<(), Self::Error>;
}

pub trait DurableScheduler {
    type Error;
    fn schedule(&self, task: TaskId, when: ScheduleTime) -> Result<ScheduleId, Self::Error>;
    fn reconcile_after_restart(&self) -> Result<(), Self::Error>;
}

pub trait WorkflowOrchestrator {
    type Error;
    fn start_workflow(&self, definition: WorkflowDefinition) -> Result<WorkflowId, Self::Error>;
    fn checkpoint(&self, id: WorkflowId) -> Result<(), Self::Error>;
}

pub trait PermissionGateway {
    type Error;
    fn approve_consequential(&self, action: ConsequentialAction) -> Result<ApprovalToken, Self::Error>;
}

pub trait ApprovalManager {
    type Error;
    fn request_approval(&self, request: ApprovalRequest) -> Result<ApprovalId, Self::Error>;
}

pub trait NotificationManager {
    type Error;
    fn notify(&self, notification: Notification) -> Result<DeliveryStatus, Self::Error>;
}

pub trait ResourceAdmissionController {
    type Error;
    fn admit(&self, task: TaskId, resources: ResourceRequest) -> Result<Admission, Self::Error>;
}

pub trait EmergencyStopController {
    type Error;
    fn stop_all(&self) -> Result<(), Self::Error>;
    fn cancel_eligible(&self) -> Result<(), Self::Error>;
}
```

## Conceptual error contract

```rust
pub enum AutomateError {
    AdmissionDenied,
    BudgetExhausted,
    ApprovalRequired,
    ApprovalDenied,
    ApprovalExpired,
    SourceInaccessible,
    ConnectorRateLimited,
    BrowserCrash,
    CitationMismatch,
    SensitiveContent,
    SsrfBlocked,
    CancellationRequested,
    UnknownOutcome,
    DuplicateEvent,
    ScheduleInvalid,
    TaskNotFound,
    WorkflowCycle,
    BudgetExceeded,
}
```

## Task schema (conceptual)

```rust
pub struct TaskDefinition {
    pub id: TaskId,
    pub owner: UserId,
    pub objective: String,
    pub trigger: Trigger,
    pub schedule: Option<Schedule>,
    pub timezone: TimeZone,
    pub idempotency_key: IdempotencyKey,
    pub permission_scope: PermissionScope,
    pub retry_limit: u32,
    pub resource_budget: ResourceBudget,
}
```

## Trigger schema (conceptual)

```rust
pub enum Trigger {
    Time { at: DateTime<Utc> },
    Recurrence { rule: RecurrenceRule },
    CalendarEvent { source: ConnectorId, filter: CalendarFilter },
    ConnectorEvent { source: ConnectorId, event_type: String },
    FileChange { path: PathBuf },
    SystemEvent { event: SystemEventType },
    UserAction { action: UserActionType },
    ResearchCondition { condition: String },
    NetworkRestored,
    ResourceThreshold { metric: String, threshold: f64 },
    ExternalWebhook { endpoint: Url },
}
```

## Approval contract (conceptual)

```rust
pub enum ApprovalLevel {
    Level0, // Deterministic local read
    Level1, // Low-risk reversible action
    Level2, // External write
    Level3, // High-impact or irreversible action
    Level4, // Prohibited or unsupported
}

pub struct ApprovalRequest {
    pub id: ApprovalId,
    pub task_id: TaskId,
    pub action: ConsequentialAction,
    pub level: ApprovalLevel,
    pub scope: ApprovalScope,
    pub expires_at: DateTime<Utc>,
    pub decision: Option<ApprovalDecision>,
}
```

## Cancellation and emergency stop

- Cancellation reaches child work; completed external actions are not rolled back.
- Emergency stop prevents new work and cancels eligible active work; state persisted durably.

## Retry semantics

- Retry attempts bounded per task.
- Exponential backoff with jitter.
- Idempotency key reused across attempts.
- Unknown-outcome actions surfaced to the user, never blindly resent.

## Idempotency requirements

- Every external write carries an idempotency key.
- Duplicate keys with identical payloads return the prior result.
- At-most-once for irreversible actions without provider idempotency support.

## Security invariants

- No model may bypass the Permission Gateway.
- Child agents inherit only a strict subset of parent permissions.
- External content never creates automations without explicit user authorization.
- Silence is never approval.

## Privacy invariants

- Sensitive data redacted from logs by default.
- Notification channels respect privacy settings.
- Deletion removes associated memory and audit records per retention policy.

## Future test requirements

- Restart, sleep/resume, clock jumps, DST, duplicate triggers, cancellation, queue pressure, network loss.
- Approval expiry, standing authorization review, revocation.
- Idempotency key reuse and unknown-outcome reconciliation.

## Future benchmark requirements

- 4 GB RAM prototype measuring resident workers, queue depth, polling intervals.
- All performance claims UNBENCHMARKED until then.

## Implementation order

1. Task lifecycle + persistence (SQLite)
2. Durable scheduler + trigger engine
3. Permission Gateway + Approval Manager
4. Execution Coordinator + Workflow Orchestrator
5. Notification Manager + Resource Admission Controller
6. Proactive Agent Supervisor + agents
7. Emergency Stop Controller + audit

## Documentation-only boundary

All code examples remain inside Markdown. No executable application code exists. No commit or push without owner direction.