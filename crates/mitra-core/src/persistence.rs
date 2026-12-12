//! Durable SQLite-backed task persistence for Stage 1B.
//!
//! All mutations are atomic SQLite transactions using `BEGIN IMMEDIATE` to
//! serialize writers. No ORM is used. No secrets are stored in plaintext.
//! The in-memory `TaskTable` from Stage 1A is retained for non-durable use;
//! `TaskStore` is the durable path for Stage 1B.

use crate::error::{MitraError, MitraResult};
use crate::lifecycle::CancellationOutcome;
use crate::lifecycle::{
    AttemptGeneration, Clock, StateVersion, Task, TaskId, TaskState, TransitionRecord,
    allowed_transitions, parse_task_state, task_state_to_str,
};
use rusqlite::{Connection, TransactionBehavior, params};
use std::path::Path;

/// Durable task store backed by SQLite.
pub struct TaskStore {
    pub(crate) conn: Connection,
}

impl TaskStore {
    /// Open (or create) the SQLite database at `path`.
    /// The parent directory is created if missing.
    pub fn open(path: &Path) -> MitraResult<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| MitraError::Io(e.to_string()))?;
            }
        }

        let conn = Connection::open(path).map_err(|e| MitraError::Io(e.to_string()))?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL; \
             PRAGMA synchronous = NORMAL;",
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        Self::init_schema(&conn)?;

        Ok(TaskStore { conn })
    }

    fn init_schema(conn: &Connection) -> MitraResult<()> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); \
             INSERT OR IGNORE INTO schema_meta (key, value) VALUES ('schema_version', '1'); \
             CREATE TABLE IF NOT EXISTS tasks ( \
               id INTEGER PRIMARY KEY, \
               state TEXT NOT NULL, \
               version INTEGER NOT NULL, \
               generation INTEGER NOT NULL, \
               reason TEXT NOT NULL, \
               created_at_ms INTEGER NOT NULL, \
               updated_at_ms INTEGER NOT NULL, \
               cancellation_requested_at_ms INTEGER, \
               cancellation_confirmed_at_ms INTEGER, \
               cancellation_reason TEXT, \
               recovery_required INTEGER NOT NULL DEFAULT 0, \
               recovery_reason TEXT, \
               recovered_at_ms INTEGER \
             ); \
             CREATE TABLE IF NOT EXISTS task_journal ( \
               id INTEGER PRIMARY KEY AUTOINCREMENT, \
               task_id INTEGER NOT NULL, \
               from_state TEXT, \
               to_state TEXT NOT NULL, \
               version INTEGER NOT NULL, \
               generation INTEGER NOT NULL, \
               timestamp_ms INTEGER NOT NULL, \
               reason TEXT NOT NULL, \
               FOREIGN KEY (task_id) REFERENCES tasks(id) \
             ); \
             CREATE INDEX IF NOT EXISTS idx_task_journal_task_id ON task_journal(task_id); \
             CREATE INDEX IF NOT EXISTS idx_tasks_state ON tasks(state); \
             CREATE TABLE IF NOT EXISTS audit_records ( \
               id INTEGER PRIMARY KEY AUTOINCREMENT, \
               kind TEXT NOT NULL, \
               actor TEXT NOT NULL, \
               action TEXT NOT NULL, \
               scope TEXT NOT NULL, \
               outcome TEXT NOT NULL, \
               timestamp_ms INTEGER NOT NULL, \
               details TEXT, \
               correlation_id TEXT \
             ); \
             CREATE INDEX IF NOT EXISTS idx_audit_records_actor ON audit_records(actor); \
             UPDATE schema_meta SET value = '2' WHERE key = 'schema_version';",
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        Ok(())
    }

    /// Create a new task in `Created` state.
    pub fn create_task(&mut self, id: TaskId, clock: &dyn Clock) -> MitraResult<Task> {
        let now = clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let exists: bool = tx
            .query_row(
                "SELECT COUNT(*) > 0 FROM tasks WHERE id = ?1",
                params![id.0],
                |row| row.get(0),
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;

        if exists {
            return Err(MitraError::Lifecycle {
                operation: format!("create task {:?}", id),
                reason: "duplicate task identifier".into(),
            });
        }

        let record = TransitionRecord {
            task_id: id,
            from: None,
            to: TaskState::Created,
            timestamp_ms: now,
            version: StateVersion(1),
            generation: AttemptGeneration(1),
            reason: "created".into(),
        };

        tx.execute(
            "INSERT INTO tasks (id, state, version, generation, reason, created_at_ms, updated_at_ms, recovery_required)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
            params![
                id.0,
                task_state_to_str(&TaskState::Created),
                1,
                1,
                "created",
                now,
                now
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.execute(
            "INSERT INTO task_journal (task_id, from_state, to_state, version, generation, timestamp_ms, reason)
             VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.0,
                task_state_to_str(&TaskState::Created),
                1,
                1,
                now,
                "created"
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.commit().map_err(|e| MitraError::Io(e.to_string()))?;

        Ok(Task {
            id,
            state: TaskState::Created,
            version: StateVersion(1),
            generation: AttemptGeneration(1),
            journal: vec![record],
        })
    }

    /// Read a task by id. Returns `None` if the task does not exist.
    pub fn get_task(&self, id: TaskId) -> MitraResult<Option<Task>> {
        let result = self.conn.query_row(
            "SELECT id, state, version, generation, reason, created_at_ms, updated_at_ms,
                    cancellation_requested_at_ms, cancellation_confirmed_at_ms, cancellation_reason,
                    recovery_required, recovery_reason, recovered_at_ms
             FROM tasks WHERE id = ?1",
            params![id.0],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                    row.get::<_, Option<i64>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, i64>(10)?,
                    row.get::<_, Option<String>>(11)?,
                    row.get::<_, Option<i64>>(12)?,
                ))
            },
        );

        let data = match result {
            Ok(d) => d,
            Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
            Err(e) => return Err(MitraError::Io(e.to_string())),
        };

        let journal = self.load_journal(data.0)?;
        let state = parse_task_state(&data.1).ok_or_else(|| MitraError::Lifecycle {
            operation: format!("get task {:?}", id),
            reason: format!("unknown state '{}'", data.1),
        })?;

        Ok(Some(Task {
            id: TaskId(data.0 as u64),
            state,
            version: StateVersion(data.2 as u64),
            generation: AttemptGeneration(data.3 as u64),
            journal,
        }))
    }

    /// Transition a task to a new state, validating the transition table.
    pub fn transition(
        &mut self,
        id: TaskId,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        self.transition_internal(id, to, reason.into(), clock, None, None)
    }

    /// Compare-and-swap transition: reject if observed version/generation don't match.
    pub fn transition_cas(
        &mut self,
        id: TaskId,
        expected_version: StateVersion,
        expected_generation: AttemptGeneration,
        to: TaskState,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        self.transition_internal(
            id,
            to,
            reason.into(),
            clock,
            Some(expected_version),
            Some(expected_generation),
        )
    }

    #[allow(clippy::type_complexity)]
    fn transition_internal(
        &mut self,
        id: TaskId,
        to: TaskState,
        reason: String,
        clock: &dyn Clock,
        expected_version: Option<StateVersion>,
        expected_generation: Option<AttemptGeneration>,
    ) -> MitraResult<TransitionRecord> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let current: Option<(
            i64,            // id
            String,         // state
            i64,            // version
            i64,            // generation
            i64,            // recovery_required
            Option<String>, // recovery_reason
            Option<i64>,    // recovered_at_ms
            i64,            // created_at_ms
            i64,            // updated_at_ms
        )> = match tx.query_row(
            "SELECT id, state, version, generation, recovery_required, recovery_reason,
                     recovered_at_ms, created_at_ms, updated_at_ms
             FROM tasks WHERE id = ?1",
            params![id.0],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                ))
            },
        ) {
            Ok(c) => Some(c),
            Err(rusqlite::Error::QueryReturnedNoRows) => None,
            Err(e) => return Err(MitraError::Io(e.to_string())),
        };

        let (
            _db_id,
            state_str,
            version,
            generation,
            recovery_required,
            recovery_reason,
            recovered_at_ms,
            _created_at,
            _updated_at,
        ) = match current {
            Some(c) => c,
            None => {
                return Err(MitraError::NotFound {
                    kind: "task".into(),
                    id: id.0.to_string(),
                });
            }
        };

        let from_state = parse_task_state(&state_str).ok_or_else(|| MitraError::Lifecycle {
            operation: format!("transition task {:?}", id),
            reason: format!("unknown state '{state_str}'"),
        })?;

        // Terminal state protection.
        if from_state.is_terminal() {
            return Err(MitraError::Lifecycle {
                operation: format!("transition {:?} -> {:?}", from_state, to),
                reason: "terminal state cannot transition".into(),
            });
        }

        // Transition table validation.
        let permitted = allowed_transitions(from_state);
        if !permitted.contains(&to) {
            return Err(MitraError::Lifecycle {
                operation: format!("transition {:?} -> {:?}", from_state, to),
                reason: "transition not permitted by the lifecycle table".into(),
            });
        }

        // CAS validation.
        if let Some(ev) = expected_version {
            if StateVersion(version as u64) != ev {
                return Err(MitraError::Lifecycle {
                    operation: format!("compare-and-swap {:?} -> {:?}", from_state, to),
                    reason: "stale state version or attempt generation".into(),
                });
            }
        }
        if let Some(eg) = expected_generation {
            if AttemptGeneration(generation as u64) != eg {
                return Err(MitraError::Lifecycle {
                    operation: format!("compare-and-swap {:?} -> {:?}", from_state, to),
                    reason: "stale state version or attempt generation".into(),
                });
            }
        }

        let now = clock.now_ms();
        let new_version = StateVersion(version as u64 + 1);
        let new_generation = if to == TaskState::Running {
            AttemptGeneration(generation as u64 + 1)
        } else {
            AttemptGeneration(generation as u64)
        };
        let reason_str = reason;

        // Recovery bookkeeping: entering `RecoveryRequired` flags the task for
        // operator-led recovery; leaving it clears the flag and stamps when
        // recovery was acted on. Other transitions preserve the existing flag.
        let new_recovery_required = if to == TaskState::RecoveryRequired {
            1
        } else if from_state == TaskState::RecoveryRequired {
            0
        } else {
            recovery_required
        };
        let new_recovery_reason = if to == TaskState::RecoveryRequired {
            Some(reason_str.clone())
        } else if from_state == TaskState::RecoveryRequired {
            None
        } else {
            recovery_reason
        };
        let new_recovered_at_ms = if from_state == TaskState::RecoveryRequired {
            Some(now as i64)
        } else {
            recovered_at_ms
        };

        tx.execute(
            "UPDATE tasks SET state = ?1, version = ?2, generation = ?3, reason = ?4, updated_at_ms = ?5,
                     recovery_required = ?6, recovery_reason = ?7, recovered_at_ms = ?8 WHERE id = ?9",
            params![
                task_state_to_str(&to),
                new_version.0,
                new_generation.0,
                reason_str,
                now,
                new_recovery_required,
                new_recovery_reason,
                new_recovered_at_ms,
                id.0
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        let record = TransitionRecord {
            task_id: id,
            from: Some(from_state),
            to,
            timestamp_ms: now,
            version: new_version,
            generation: new_generation,
            reason: reason_str,
        };

        tx.execute(
            "INSERT INTO task_journal (task_id, from_state, to_state, version, generation, timestamp_ms, reason)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id.0,
                task_state_to_str(&from_state),
                task_state_to_str(&to),
                new_version.0,
                new_generation.0,
                now,
                record.reason
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.commit().map_err(|e| MitraError::Io(e.to_string()))?;

        Ok(record)
    }

    /// List task IDs by state, ordered by id.
    pub fn list_tasks_by_state(&self, state: TaskState) -> MitraResult<Vec<TaskId>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM tasks WHERE state = ?1 ORDER BY id")
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let rows = stmt
            .query_map(params![task_state_to_str(&state)], |row| {
                row.get::<_, i64>(0).map(|v| TaskId(v as u64))
            })
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let mut ids = Vec::new();
        for row in rows {
            ids.push(row.map_err(|e| MitraError::Io(e.to_string()))?);
        }
        Ok(ids)
    }

    /// Request cancellation of a task. Transitions to `Cancelling`.
    pub fn request_cancellation(
        &mut self,
        id: TaskId,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<CancellationOutcome> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let state_str: Option<String> = match tx.query_row(
            "SELECT state FROM tasks WHERE id = ?1",
            params![id.0],
            |row| row.get(0),
        ) {
            Ok(s) => Some(s),
            Err(rusqlite::Error::QueryReturnedNoRows) => None,
            Err(e) => return Err(MitraError::Io(e.to_string())),
        };

        let state_str = match state_str {
            Some(s) => s,
            None => {
                return Err(MitraError::NotFound {
                    kind: "task".into(),
                    id: id.0.to_string(),
                });
            }
        };

        let from_state = parse_task_state(&state_str).ok_or_else(|| MitraError::Lifecycle {
            operation: format!("cancel task {:?}", id),
            reason: format!("unknown state '{state_str}'"),
        })?;

        if from_state.is_terminal() {
            return Err(MitraError::Lifecycle {
                operation: "cancel".into(),
                reason: "cannot cancel a terminal task".into(),
            });
        }

        if from_state == TaskState::Cancelling {
            return Ok(CancellationOutcome::AlreadyCancelling);
        }

        let now = clock.now_ms();
        let reason_str = reason.into();

        let current_version: i64 = tx
            .query_row(
                "SELECT version FROM tasks WHERE id = ?1",
                params![id.0],
                |row| row.get(0),
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;
        let current_generation: i64 = tx
            .query_row(
                "SELECT generation FROM tasks WHERE id = ?1",
                params![id.0],
                |row| row.get(0),
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;
        let new_version = StateVersion(current_version as u64 + 1);
        let new_generation = AttemptGeneration(current_generation as u64);

        tx.execute(
            "UPDATE tasks SET state = ?1, version = ?2, generation = ?3, reason = ?4, updated_at_ms = ?5,
                     cancellation_requested_at_ms = ?6, cancellation_reason = ?7 WHERE id = ?8",
            params![
                task_state_to_str(&TaskState::Cancelling),
                new_version.0,
                new_generation.0,
                reason_str,
                now,
                now,
                reason_str,
                id.0
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        let record = TransitionRecord {
            task_id: id,
            from: Some(from_state),
            to: TaskState::Cancelling,
            timestamp_ms: now,
            version: new_version,
            generation: new_generation,
            reason: reason_str.clone(),
        };

        tx.execute(
            "INSERT INTO task_journal (task_id, from_state, to_state, version, generation, timestamp_ms, reason)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id.0,
                task_state_to_str(&from_state),
                task_state_to_str(&TaskState::Cancelling),
                new_version.0,
                new_generation.0,
                now,
                record.reason
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.commit().map_err(|e| MitraError::Io(e.to_string()))?;

        Ok(CancellationOutcome::Transitioned(record))
    }

    /// Acknowledge cancellation, resolving the uncertain effect.
    pub fn acknowledge_cancellation(
        &mut self,
        id: TaskId,
        effect_uncertain: bool,
        reason: impl Into<String>,
        clock: &dyn Clock,
    ) -> MitraResult<TransitionRecord> {
        let to = if effect_uncertain {
            TaskState::RecoveryRequired
        } else {
            TaskState::Cancelled
        };
        self.transition(id, to, reason, clock)
    }

    fn load_journal(&self, task_id: i64) -> MitraResult<Vec<TransitionRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT from_state, to_state, version, generation, timestamp_ms, reason
                 FROM task_journal WHERE task_id = ?1 ORDER BY id",
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let rows = stmt
            .query_map(params![task_id], |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let mut journal = Vec::new();
        for row in rows {
            let (from_state_opt, to_state_str, version, generation, timestamp_ms, reason) =
                row.map_err(|e| MitraError::Io(e.to_string()))?;
            let to_state =
                parse_task_state(&to_state_str).ok_or_else(|| MitraError::Lifecycle {
                    operation: "load journal".into(),
                    reason: format!("unknown state '{to_state_str}'"),
                })?;
            let from_state = match &from_state_opt {
                Some(s) => Some(parse_task_state(s).ok_or_else(|| MitraError::Lifecycle {
                    operation: "load journal".into(),
                    reason: format!("unknown state '{s}'"),
                })?),
                None => None,
            };
            journal.push(TransitionRecord {
                task_id: TaskId(task_id as u64),
                from: from_state,
                to: to_state,
                timestamp_ms: timestamp_ms as u64,
                version: StateVersion(version as u64),
                generation: AttemptGeneration(generation as u64),
                reason,
            });
        }
        Ok(journal)
    }

    /// Record a durable, privacy-aware audit record and return its assigned id.
    ///
    /// Callers are responsible for redacting sensitive values before recording
    /// them (see [`crate::logging`]); this store writes exactly what it is
    /// given and never injects secrets.
    pub fn record_audit(
        &mut self,
        payload: AuditPayload<'_>,
        clock: &dyn Clock,
    ) -> MitraResult<u64> {
        let now = clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.execute(
            "INSERT INTO audit_records (kind, actor, action, scope, outcome, timestamp_ms, details, correlation_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                payload.kind,
                payload.actor,
                payload.action,
                payload.scope,
                payload.outcome,
                now,
                payload.details,
                payload.correlation_id,
            ],
        )
        .map_err(|e| MitraError::Io(e.to_string()))?;

        let id: i64 = tx
            .query_row("SELECT last_insert_rowid()", [], |row| row.get(0))
            .map_err(|e| MitraError::Io(e.to_string()))?;

        tx.commit().map_err(|e| MitraError::Io(e.to_string()))?;
        Ok(id as u64)
    }

    /// List all audit records, ordered by id.
    pub fn list_audit_records(&self) -> MitraResult<Vec<AuditRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, actor, action, scope, outcome, timestamp_ms, details, correlation_id
                 FROM audit_records ORDER BY id",
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(AuditRecord {
                    id: row.get::<_, i64>(0)? as u64,
                    kind: row.get(1)?,
                    actor: row.get(2)?,
                    action: row.get(3)?,
                    scope: row.get(4)?,
                    outcome: row.get(5)?,
                    timestamp_ms: row.get::<_, i64>(6)? as u64,
                    details: row.get(7)?,
                    correlation_id: row.get(8)?,
                })
            })
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let mut records = Vec::new();
        for row in rows {
            records.push(row.map_err(|e| MitraError::Io(e.to_string()))?);
        }
        Ok(records)
    }
}

/// Caller-supplied fields for a durable audit record.
#[derive(Debug, Clone)]
pub struct AuditPayload<'a> {
    pub kind: &'a str,
    pub actor: &'a str,
    pub action: &'a str,
    pub scope: &'a str,
    pub outcome: &'a str,
    pub details: Option<&'a str>,
    pub correlation_id: Option<&'a str>,
}

/// A single durable audit record. All fields are caller-supplied; callers
/// must redact sensitive values before recording them (see [`crate::logging`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub id: u64,
    pub kind: String,
    pub actor: String,
    pub action: String,
    pub scope: String,
    pub outcome: String,
    pub timestamp_ms: u64,
    pub details: Option<String>,
    pub correlation_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lifecycle::FakeClock;

    fn temp_db_path(suffix: u64) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("mitra_test_{suffix}.db"))
    }

    fn open_test_store(suffix: u64) -> TaskStore {
        let path = temp_db_path(suffix);
        let _ = std::fs::remove_file(&path);
        match TaskStore::open(&path) {
            Ok(store) => store,
            Err(e) => panic!("failed to open test database: {e}"),
        }
    }

    #[test]
    fn create_and_get_task() {
        let mut store = open_test_store(1);
        let clock = FakeClock::new(1000);
        let task = match store.create_task(TaskId(1), &clock) {
            Ok(t) => t,
            Err(e) => panic!("failed to create task: {e}"),
        };
        assert_eq!(task.state, TaskState::Created);
        assert_eq!(task.version, StateVersion(1));

        let loaded = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            Ok(None) => panic!("task not found after creation"),
            Err(e) => panic!("failed to get task: {e}"),
        };
        assert_eq!(loaded.state, TaskState::Created);
        assert_eq!(loaded.version, StateVersion(1));
        assert_eq!(loaded.journal.len(), 1);
    }

    #[test]
    fn duplicate_task_rejected() {
        let mut store = open_test_store(2);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create first task: {e}"),
        };
        let result = store.create_task(TaskId(1), &clock);
        assert!(result.is_err());
    }

    #[test]
    fn valid_transition_path() {
        let mut store = open_test_store(3);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task: {e}"),
        };

        match store.transition(TaskId(1), TaskState::Validating, "review", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition to Validating: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Queued, "queued", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition to Queued: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Running, "start", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition to Running: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Succeeded, "done", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition to Succeeded: {e}"),
        };

        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(task.version, StateVersion(5));
        assert_eq!(task.generation, AttemptGeneration(2));
    }

    #[test]
    fn invalid_transition_rejected() {
        let mut store = open_test_store(4);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task: {e}"),
        };

        let result = store.transition(TaskId(1), TaskState::Running, "skip", &clock);
        assert!(result.is_err());

        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Created);
        assert_eq!(task.version, StateVersion(1));
    }

    #[test]
    fn stale_cas_rejected() {
        let mut store = open_test_store(5);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task: {e}"),
        };

        match store.transition(TaskId(1), TaskState::Validating, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition: {e}"),
        };

        // Stale CAS should fail.
        let result = store.transition_cas(
            TaskId(1),
            StateVersion(1),
            AttemptGeneration(1),
            TaskState::Queued,
            "stale",
            &clock,
        );
        assert!(result.is_err());

        // Current CAS should succeed.
        match store.transition_cas(
            TaskId(1),
            StateVersion(2),
            AttemptGeneration(1),
            TaskState::Queued,
            "ok",
            &clock,
        ) {
            Ok(_) => {}
            Err(e) => panic!("current CAS should succeed: {e}"),
        };
    }

    #[test]
    fn cancellation_and_acknowledge() {
        let mut store = open_test_store(6);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task: {e}"),
        };

        match store.request_cancellation(TaskId(1), "preempt", &clock) {
            Ok(outcome) => {
                assert!(matches!(outcome, CancellationOutcome::Transitioned(_)));
            }
            Err(e) => panic!("failed to request cancellation: {e}"),
        };

        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Cancelling);

        match store.acknowledge_cancellation(TaskId(1), false, "done", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to acknowledge cancellation: {e}"),
        };

        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Cancelled);
    }

    #[test]
    fn list_tasks_by_state() {
        let mut store = open_test_store(7);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };
        match store.create_task(TaskId(2), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 2: {e}"),
        };
        match store.create_task(TaskId(3), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 3: {e}"),
        };

        match store.transition(TaskId(2), TaskState::Validating, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition task 2: {e}"),
        };
        match store.transition(TaskId(3), TaskState::Validating, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition task 3: {e}"),
        };

        let created = match store.list_tasks_by_state(TaskState::Created) {
            Ok(ids) => ids,
            Err(e) => panic!("failed to list created tasks: {e}"),
        };
        assert_eq!(created, vec![TaskId(1)]);

        let validating = match store.list_tasks_by_state(TaskState::Validating) {
            Ok(ids) => ids,
            Err(e) => panic!("failed to list validating tasks: {e}"),
        };
        assert_eq!(validating, vec![TaskId(2), TaskId(3)]);
    }

    #[test]
    fn terminal_state_protected() {
        let mut store = open_test_store(8);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Validating, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Queued, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Running, "x", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition: {e}"),
        };
        match store.transition(TaskId(1), TaskState::Succeeded, "done", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to transition: {e}"),
        };

        let result = store.transition(TaskId(1), TaskState::Running, "resurrect", &clock);
        assert!(result.is_err());

        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Succeeded);
    }

    #[test]
    fn task_not_found() {
        let mut store = open_test_store(9);
        match store.get_task(TaskId(999)) {
            Ok(Some(_)) => panic!("expected no task for id 999"),
            Ok(None) => {}
            Err(e) => panic!("unexpected error getting missing task: {e}"),
        }

        let result = store.transition(TaskId(999), TaskState::Validating, "x", &FakeClock::new(0));
        assert!(result.is_err());
    }

    #[test]
    fn audit_record_round_trip() {
        let mut store = open_test_store(10);
        let clock = FakeClock::new(1000);

        let id = match store.record_audit(
            AuditPayload {
                kind: "permission_decision",
                actor: "alice",
                action: "file:read",
                scope: "file:/tmp/note.txt",
                outcome: "Allowed",
                details: Some("details"),
                correlation_id: Some("corr-1"),
            },
            &clock,
        ) {
            Ok(id) => id,
            Err(e) => panic!("failed to record audit: {e}"),
        };
        assert_eq!(id, 1);

        let records = match store.list_audit_records() {
            Ok(r) => r,
            Err(e) => panic!("failed to list audit records: {e}"),
        };
        assert_eq!(records.len(), 1);
        let record = &records[0];
        assert_eq!(record.id, 1);
        assert_eq!(record.kind, "permission_decision");
        assert_eq!(record.actor, "alice");
        assert_eq!(record.action, "file:read");
        assert_eq!(record.scope, "file:/tmp/note.txt");
        assert_eq!(record.outcome, "Allowed");
        assert_eq!(record.timestamp_ms, 1000);
        assert_eq!(record.details, Some("details".into()));
        assert_eq!(record.correlation_id, Some("corr-1".into()));
    }

    #[test]
    fn audit_records_are_ordered_with_nullable_fields() {
        let mut store = open_test_store(11);
        let clock = FakeClock::new(1000);

        match store.record_audit(
            AuditPayload {
                kind: "k1",
                actor: "a1",
                action: "act1",
                scope: "sc1",
                outcome: "Denied",
                details: None,
                correlation_id: None,
            },
            &clock,
        ) {
            Ok(_) => {}
            Err(e) => panic!("failed to record audit: {e}"),
        };
        clock.advance(5);
        match store.record_audit(
            AuditPayload {
                kind: "k2",
                actor: "a2",
                action: "act2",
                scope: "sc2",
                outcome: "ApprovalRequired",
                details: None,
                correlation_id: None,
            },
            &clock,
        ) {
            Ok(_) => {}
            Err(e) => panic!("failed to record audit: {e}"),
        };

        let records = match store.list_audit_records() {
            Ok(r) => r,
            Err(e) => panic!("failed to list audit records: {e}"),
        };
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].kind, "k1");
        assert_eq!(records[1].kind, "k2");
        assert_eq!(records[0].details, None);
        assert_eq!(records[1].correlation_id, None);
        assert!(records[1].timestamp_ms > records[0].timestamp_ms);
    }
}
