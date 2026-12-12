//! Canonical Mitra Core task state machine.
//!
//! Implements the Stage 0-reconciled lifecycle: a single Core-owned
//! compare-and-swap state machine over `(task_id, state_version,
//! attempt_generation)`. Terminal states never reopen and cancellation is
//! cooperative. No durable scheduler is included here (Stage 1A scope).

use crate::error::{MitraError, MitraResult};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Identifiers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AttemptGeneration(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StateVersion(pub u64);

// ---------------------------------------------------------------------------
// Clock
// ---------------------------------------------------------------------------

/// A source of time in milliseconds. Injected so tests are deterministic.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// Wall-clock implementation.
pub struct SystemClock;
impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0)
    }
}

/// Deterministic clock for tests.
#[derive(Debug, Default)]
pub struct FakeClock {
    now: AtomicU64,
}

impl FakeClock {
    pub fn new(ms: u64) -> Self {
        Self {
            now: AtomicU64::new(ms),
        }
    }

    pub fn advance(&self, ms: u64) {
        self.now.fetch_add(ms, Ordering::Relaxed);
    }
}

impl Clock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.now.load(Ordering::Relaxed)
    }
}

// ---------------------------------------------------------------------------
// States
// ---------------------------------------------------------------------------

/// Canonical task states. `Mitra Core` is the lifecycle owner and is the only
/// component permitted to compare-and-swap task state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskState {
    Created,
    Validating,
    AwaitingAuthorization,
    Scheduled,
    Queued,
    Admitted,
    Running,
    Waiting,
    RetryScheduled,
    RecoveryRequired,
    Cancelling,
    Cancelled,
    Succeeded,
    Failed,
    TimedOut,
    Expired,
}

impl TaskState {
    /// Terminal states never transition again.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            TaskState::Cancelled
                | TaskState::Succeeded
                | TaskState::Failed
                | TaskState::TimedOut
                | TaskState::Expired
        )
    }

    pub fn is_nonterminal(self) -> bool {
        !self.is_terminal()
    }
}

/// Returns the transitions permitted out of `from`.
pub(crate) fn allowed_transitions(from: TaskState) -> &'static [TaskState] {
    match from {
        TaskState::Created => &[TaskState::Validating, TaskState::Cancelling],
        TaskState::Validating => &[
            TaskState::AwaitingAuthorization,
            TaskState::Queued,
            TaskState::Failed,
            TaskState::Cancelling,
        ],
        TaskState::AwaitingAuthorization => {
            &[TaskState::Queued, TaskState::Failed, TaskState::Cancelling]
        }
        TaskState::Scheduled => &[TaskState::Queued, TaskState::Expired, TaskState::Cancelling],
        TaskState::Queued => &[TaskState::Running, TaskState::Failed, TaskState::Cancelling],
        TaskState::Admitted => &[TaskState::Running, TaskState::Cancelling],
        TaskState::Running => &[
            TaskState::Waiting,
            TaskState::RetryScheduled,
            TaskState::RecoveryRequired,
            TaskState::Succeeded,
            TaskState::Failed,
            TaskState::TimedOut,
            TaskState::Cancelling,
        ],
        TaskState::Waiting => &[
            TaskState::Queued,
            TaskState::Failed,
            TaskState::TimedOut,
            TaskState::Cancelling,
        ],
        TaskState::RetryScheduled => &[
            TaskState::Queued,
            TaskState::Failed,
            TaskState::TimedOut,
            TaskState::Cancelling,
        ],
        TaskState::RecoveryRequired => &[
            TaskState::Queued,
            TaskState::Succeeded,
            TaskState::Failed,
            TaskState::Cancelling,
        ],
        TaskState::Cancelling => &[TaskState::Cancelled, TaskState::RecoveryRequired],
        TaskState::Cancelled
        | TaskState::Succeeded
        | TaskState::Failed
        | TaskState::TimedOut
        | TaskState::Expired => &[],
    }
}

// ---------------------------------------------------------------------------
// Journal
// ---------------------------------------------------------------------------

/// A single journaled state transition, immutable once written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRecord {
    pub task_id: TaskId,
    pub from: Option<TaskState>,
    pub to: TaskState,
    pub timestamp_ms: u64,
    pub version: StateVersion,
    pub generation: AttemptGeneration,
    pub reason: String,
}

// ---------------------------------------------------------------------------
// Task
// ---------------------------------------------------------------------------

/// A single task with its lifecycle state. All mutations go through
/// [`Task::transition`] or [`Task::transition_cas`], which validate against
/// the transition table and journal the result.
#[derive(Debug, Clone)]
pub struct Task {
    pub id: TaskId,
    pub state: TaskState,
    pub version: StateVersion,
    pub generation: AttemptGeneration,
    pub journal: Vec<TransitionRecord>,
}

#[allow(clippy::new_without_default)]
impl Task {
    pub fn new(id: TaskId, clock: &dyn Clock) -> Self {
        let now = clock.now_ms();
        let record = TransitionRecord {
            task_id: id,
            from: None,
            to: TaskState::Created,
            timestamp_ms: now,
            version: StateVersion(1),
            generation: AttemptGeneration(1),
            reason: "created".into(),
        };
        Self {
            id,
            state: TaskState::Created,
            version: StateVersion(1),
            generation: AttemptGeneration(1),
            journal: vec![record],
        }
    }

    /// Validate and apply a transition, journaling it on success.
    pub fn transition(
        &mut self,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        if self.state.is_terminal() {
            return Err(MitraError::Lifecycle {
                operation: format!("transition {:?} -> {:?}", self.state, to),
                reason: "terminal state cannot transition".into(),
            });
        }
        let permitted = allowed_transitions(self.state);
        if !permitted.contains(&to) {
            return Err(MitraError::Lifecycle {
                operation: format!("transition {:?} -> {:?}", self.state, to),
                reason: "transition not permitted by the lifecycle table".into(),
            });
        }

        let from = self.state;
        self.state = to;
        self.version = StateVersion(self.version.0.saturating_add(1));
        if to == TaskState::Running {
            self.generation = AttemptGeneration(self.generation.0.saturating_add(1));
        }

        let record = TransitionRecord {
            task_id: self.id,
            from: Some(from),
            to,
            timestamp_ms: clock.now_ms(),
            version: self.version,
            generation: self.generation,
            reason: reason.into(),
        };
        self.journal.push(record.clone());
        Ok(record)
    }

    /// Compare-and-swap transition. Rejects when the caller's observed
    /// `version`/`generation` no longer matches the task, preventing stale
    /// writers from clobbering newer state.
    pub fn transition_cas(
        &mut self,
        expected_version: StateVersion,
        expected_generation: AttemptGeneration,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        if self.version != expected_version || self.generation != expected_generation {
            return Err(MitraError::Lifecycle {
                operation: format!("compare-and-swap {:?} -> {:?}", self.state, to),
                reason: "stale state version or attempt generation".into(),
            });
        }
        self.transition(to, reason, clock)
    }

    /// Request cancellation. Idempotent: requesting while already
    /// `Cancelling` succeeds without adding a journal entry.
    pub fn request_cancellation(
        &mut self,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<CancellationOutcome> {
        if self.state.is_terminal() {
            return Err(MitraError::Lifecycle {
                operation: "cancel".into(),
                reason: "cannot cancel a terminal task".into(),
            });
        }
        if self.state == TaskState::Cancelling {
            return Ok(CancellationOutcome::AlreadyCancelling);
        }
        let record = self.transition(TaskState::Cancelling, reason, clock)?;
        Ok(CancellationOutcome::Transitioned(record))
    }

    /// Acknowledge cancellation, resolving the uncertain effect.
    pub fn acknowledge_cancellation(
        &mut self,
        effect_uncertain: bool,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        if self.state != TaskState::Cancelling {
            return Err(MitraError::Lifecycle {
                operation: "acknowledge cancellation".into(),
                reason: "task is not in the Cancelling state".into(),
            });
        }
        let to = if effect_uncertain {
            TaskState::RecoveryRequired
        } else {
            TaskState::Cancelled
        };
        self.transition(to, reason, clock)
    }
}

/// Outcome of a cancellation request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancellationOutcome {
    AlreadyCancelling,
    Transitioned(TransitionRecord),
}

// ---------------------------------------------------------------------------
// State string encoding (for durable storage)
// ---------------------------------------------------------------------------

/// Canonical storage string for a task state, used by the durable layer.
pub(crate) fn task_state_to_str(state: &TaskState) -> &'static str {
    match state {
        TaskState::Created => "Created",
        TaskState::Validating => "Validating",
        TaskState::AwaitingAuthorization => "AwaitingAuthorization",
        TaskState::Scheduled => "Scheduled",
        TaskState::Queued => "Queued",
        TaskState::Admitted => "Admitted",
        TaskState::Running => "Running",
        TaskState::Waiting => "Waiting",
        TaskState::RetryScheduled => "RetryScheduled",
        TaskState::RecoveryRequired => "RecoveryRequired",
        TaskState::Cancelling => "Cancelling",
        TaskState::Cancelled => "Cancelled",
        TaskState::Succeeded => "Succeeded",
        TaskState::Failed => "Failed",
        TaskState::TimedOut => "TimedOut",
        TaskState::Expired => "Expired",
    }
}

/// Parse a storage string into a task state. Returns `None` for unknown strings.
pub(crate) fn parse_task_state(s: &str) -> Option<TaskState> {
    match s {
        "Created" => Some(TaskState::Created),
        "Validating" => Some(TaskState::Validating),
        "AwaitingAuthorization" => Some(TaskState::AwaitingAuthorization),
        "Scheduled" => Some(TaskState::Scheduled),
        "Queued" => Some(TaskState::Queued),
        "Admitted" => Some(TaskState::Admitted),
        "Running" => Some(TaskState::Running),
        "Waiting" => Some(TaskState::Waiting),
        "RetryScheduled" => Some(TaskState::RetryScheduled),
        "RecoveryRequired" => Some(TaskState::RecoveryRequired),
        "Cancelling" => Some(TaskState::Cancelling),
        "Cancelled" => Some(TaskState::Cancelled),
        "Succeeded" => Some(TaskState::Succeeded),
        "Failed" => Some(TaskState::Failed),
        "TimedOut" => Some(TaskState::TimedOut),
        "Expired" => Some(TaskState::Expired),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Task table (in-memory, non-durable)
// ---------------------------------------------------------------------------

/// Non-durable in-memory table of tasks by id. Intended for tests and the
/// synthetic CLI demo; no persistence is part of Stage 1A.
#[derive(Debug, Default)]
pub struct TaskTable {
    tasks: HashMap<TaskId, Task>,
}

impl TaskTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, task: Task) -> Option<Task> {
        self.tasks.insert(task.id, task)
    }

    pub fn get(&self, id: TaskId) -> Option<&Task> {
        self.tasks.get(&id)
    }

    pub fn get_mut(&mut self, id: TaskId) -> Option<&mut Task> {
        self.tasks.get_mut(&id)
    }

    pub fn transition(
        &mut self,
        id: TaskId,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        let task = self.get_mut(id).ok_or_else(|| MitraError::NotFound {
            kind: "task".into(),
            id: id.0.to_string(),
        })?;
        task.transition(to, reason, clock)
    }

    pub fn transition_cas(
        &mut self,
        id: TaskId,
        expected_version: StateVersion,
        expected_generation: AttemptGeneration,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        let task = self.get_mut(id).ok_or_else(|| MitraError::NotFound {
            kind: "task".into(),
            id: id.0.to_string(),
        })?;
        task.transition_cas(expected_version, expected_generation, to, reason, clock)
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn ids(&self) -> Vec<TaskId> {
        self.tasks.keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock() -> FakeClock {
        FakeClock::new(1000)
    }

    #[test]
    fn full_valid_path_advances_version() {
        let mut task = Task::new(TaskId(1), &clock());
        assert_eq!(task.state, TaskState::Created);
        assert_eq!(task.version, StateVersion(1));

        let r = match task.transition(TaskState::Validating, "review", &clock()) {
            Ok(r) => r,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert_eq!(task.state, TaskState::Validating);
        assert_eq!(r.version, StateVersion(2));

        let r = match task.transition(TaskState::Queued, "queued", &clock()) {
            Ok(r) => r,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert_eq!(r.version, StateVersion(3));

        let r = match task.transition(TaskState::Running, "start", &clock()) {
            Ok(r) => r,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert_eq!(task.state, TaskState::Running);
        // New attempt generation when entering Running.
        assert_eq!(task.generation, AttemptGeneration(2));
        assert_eq!(r.generation, AttemptGeneration(2));

        let r = match task.transition(TaskState::Succeeded, "done", &clock()) {
            Ok(r) => r,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(r.version, StateVersion(5));
    }

    #[test]
    fn invalid_transition_rejected_and_state_unchanged() {
        let mut task = Task::new(TaskId(1), &clock());
        let before = task.state;
        assert!(
            task.transition(TaskState::Running, "skip", &clock())
                .is_err()
        );
        assert_eq!(task.state, before);
        assert_eq!(task.version, StateVersion(1));
    }

    #[test]
    fn terminal_state_protected() {
        let mut task = Task::new(TaskId(1), &clock());
        match task.transition(TaskState::Validating, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Queued, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Running, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Succeeded, "done", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        assert!(
            task.transition(TaskState::Running, "resurrect", &clock())
                .is_err()
        );
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(task.journal.len(), 5); // created + 4 transitions
    }

    #[test]
    fn cas_stale_rejected() {
        let mut task = Task::new(TaskId(1), &clock());
        let stale_version = task.version;
        let stale_generation = task.generation;
        match task.transition(TaskState::Validating, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        assert!(
            task.transition_cas(
                stale_version,
                stale_generation,
                TaskState::Queued,
                "stale",
                &clock()
            )
            .is_err()
        );
        // Current CAS succeeds.
        assert!(
            task.transition_cas(
                task.version,
                task.generation,
                TaskState::Queued,
                "ok",
                &clock()
            )
            .is_ok()
        );
    }

    #[test]
    fn cancellation_request_idempotent() {
        let mut task = Task::new(TaskId(1), &clock());
        let before = task.journal.len();
        assert!(matches!(
            task.request_cancellation("c1", &clock()),
            Ok(CancellationOutcome::Transitioned(_))
        ));
        assert_eq!(task.state, TaskState::Cancelling);
        assert!(matches!(
            task.request_cancellation("c2", &clock()),
            Ok(CancellationOutcome::AlreadyCancelling)
        ));
        // Exactly one transition added for the request.
        assert_eq!(task.journal.len(), before + 1);
    }

    #[test]
    fn cancellation_on_terminal_rejected() {
        let mut task = Task::new(TaskId(1), &clock());
        match task.transition(TaskState::Validating, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Queued, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Running, "x", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match task.transition(TaskState::Succeeded, "done", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        assert!(task.request_cancellation("c", &clock()).is_err());
        assert_eq!(task.state, TaskState::Succeeded);
    }

    #[test]
    fn acknowledge_cancellation_certain_and_uncertain() {
        let mut certain = Task::new(TaskId(1), &clock());
        match certain.request_cancellation("c", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match certain.acknowledge_cancellation(false, "done", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        assert_eq!(certain.state, TaskState::Cancelled);

        let mut uncertain = Task::new(TaskId(2), &clock());
        match uncertain.request_cancellation("c", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        match uncertain.acknowledge_cancellation(true, "uncertain", &clock()) {
            Ok(_) => {}
            Err(err) => panic!("unexpected error: {err}"),
        }
        assert_eq!(uncertain.state, TaskState::RecoveryRequired);
    }

    #[test]
    fn task_table_insert_get_transition() {
        let mut table = TaskTable::new();
        let task = Task::new(TaskId(42), &clock());
        table.insert(task);
        assert_eq!(table.len(), 1);
        assert!(table.get(TaskId(42)).is_some());
        assert!(table.get(TaskId(43)).is_none());
        let record = match table.transition(TaskId(42), TaskState::Validating, "x", &clock()) {
            Ok(r) => r,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert_eq!(record.task_id, TaskId(42));
        match table.get(TaskId(42)) {
            Some(task) => assert_eq!(task.state, TaskState::Validating),
            None => panic!("task 42 not found"),
        }
    }
}
