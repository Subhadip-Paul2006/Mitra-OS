//! Deterministic crash recovery for durable tasks.
//!
//! After a crash, the durable task table may hold tasks in in-flight states
//! whose effects are uncertain (`Running`, `Cancelling`, `Waiting`).
//! `TaskStore::recover` applies one deterministic rule per state and journals
//! every change, so a recovery pass is repeatable and auditable. The method
//! is idempotent: a second pass records nothing.

use crate::error::{MitraError, MitraResult};
use crate::lifecycle::{
    AttemptGeneration, Clock, StateVersion, TaskId, TaskState, parse_task_state, task_state_to_str,
};
use crate::persistence::TaskStore;
use rusqlite::{TransactionBehavior, params};

/// Outcome of recovering a single task after a crash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryRecord {
    pub task_id: TaskId,
    pub from: TaskState,
    pub to: TaskState,
    pub reason: String,
}

impl TaskStore {
    /// Recover every task left in an in-flight state after a crash.
    ///
    /// Deterministic rules, all applied inside one `BEGIN IMMEDIATE`
    /// transaction so the pass is atomic:
    ///
    /// - `Running`      -> `RecoveryRequired` ("execution in-flight at crash")
    /// - `Cancelling`   -> `RecoveryRequired` ("cancellation effect uncertain")
    /// - `Waiting`      -> `Failed` ("interrupted while waiting")
    /// - every other state is left unchanged.
    ///
    /// Recovery transitions bump the state version and journal the change like
    /// any other transition. The method is idempotent.
    pub fn recover(&mut self, clock: &dyn Clock) -> MitraResult<Vec<RecoveryRecord>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let raw: Vec<(i64, String, u64, u64)> = {
            let mut stmt = tx
                .prepare(
                    "SELECT id, state, version, generation FROM tasks WHERE ?1 = 1 ORDER BY id",
                )
                .map_err(|e| MitraError::Io(e.to_string()))?;
            let rows = stmt
                .query_map(params![1], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)? as u64,
                        row.get::<_, i64>(3)? as u64,
                    ))
                })
                .map_err(|e| MitraError::Io(e.to_string()))?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row.map_err(|e| MitraError::Io(e.to_string()))?);
            }
            out
        };

        let due: Vec<(i64, TaskState, u64, u64)> = raw
            .into_iter()
            .map(|(db_id, state_str, version, generation)| {
                parse_task_state(&state_str)
                    .map(|state| (db_id, state, version, generation))
                    .ok_or_else(|| MitraError::Lifecycle {
                        operation: "recover".into(),
                        reason: format!("unknown state '{state_str}' in tasks table"),
                    })
            })
            .collect::<MitraResult<Vec<_>>>()?;

        let mut records = Vec::new();
        let now = clock.now_ms();
        for (db_id, state, version, generation) in due {
            let (to, reason): (TaskState, String) = match state {
                TaskState::Running => (
                    TaskState::RecoveryRequired,
                    "crash recovery: execution in-flight at crash".to_string(),
                ),
                TaskState::Cancelling => (
                    TaskState::RecoveryRequired,
                    "crash recovery: cancellation effect uncertain at crash".to_string(),
                ),
                TaskState::Waiting => (
                    TaskState::Failed,
                    "crash recovery: interrupted while waiting".to_string(),
                ),
                _ => continue,
            };

            let new_version = StateVersion(version + 1);
            let new_generation = AttemptGeneration(generation);

            tx.execute(
                "UPDATE tasks SET state = ?1, version = ?2, generation = ?3, reason = ?4,
                     updated_at_ms = ?5, recovery_required = 1, recovery_reason = ?6 WHERE id = ?7",
                params![
                    task_state_to_str(&to),
                    new_version.0,
                    new_generation.0,
                    reason.as_str(),
                    now,
                    reason.as_str(),
                    db_id,
                ],
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;

            tx.execute(
                "INSERT INTO task_journal (task_id, from_state, to_state, version, generation, timestamp_ms, reason)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    db_id,
                    task_state_to_str(&state),
                    task_state_to_str(&to),
                    new_version.0,
                    new_generation.0,
                    now,
                    reason.as_str(),
                ],
            )
            .map_err(|e| MitraError::Io(e.to_string()))?;

            records.push(RecoveryRecord {
                task_id: TaskId(db_id as u64),
                from: state,
                to,
                reason,
            });
        }

        tx.commit().map_err(|e| MitraError::Io(e.to_string()))?;
        Ok(records)
    }

    /// List task IDs flagged `recovery_required = 1`, ordered by id.
    pub fn list_recovery_required(&self) -> MitraResult<Vec<TaskId>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM tasks WHERE recovery_required = 1 ORDER BY id")
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0).map(|v| TaskId(v as u64)))
            .map_err(|e| MitraError::Io(e.to_string()))?;

        let mut ids = Vec::new();
        for row in rows {
            ids.push(row.map_err(|e| MitraError::Io(e.to_string()))?);
        }
        Ok(ids)
    }

    /// Return the `recovery_required` flag for a task, if the task exists.
    pub fn recovery_flag(&self, id: TaskId) -> MitraResult<Option<bool>> {
        match self.conn.query_row(
            "SELECT recovery_required FROM tasks WHERE id = ?1",
            params![id.0],
            |row| row.get::<_, i64>(0),
        ) {
            Ok(v) => Ok(Some(v != 0)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(MitraError::Io(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lifecycle::FakeClock;

    fn open_test_store(suffix: u64) -> TaskStore {
        let path = std::env::temp_dir().join(format!("mitra_recovery_{suffix}.db"));
        let _ = std::fs::remove_file(&path);
        match TaskStore::open(&path) {
            Ok(store) => store,
            Err(e) => panic!("failed to open test database: {e}"),
        }
    }

    fn advance_through(store: &mut TaskStore, id: TaskId, states: &[TaskState], clock: &FakeClock) {
        for to in states {
            match store.transition(id, *to, "advance", clock) {
                Ok(_) => {}
                Err(e) => panic!("failed to transition {id:?} to {to:?}: {e}"),
            }
        }
    }

    #[test]
    fn recover_marks_in_flight_tasks() {
        let mut store = open_test_store(31);
        let clock = FakeClock::new(1000);

        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(1),
            &[TaskState::Validating, TaskState::Queued, TaskState::Running],
            &clock,
        );

        match store.create_task(TaskId(2), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 2: {e}"),
        };
        match store.transition(TaskId(2), TaskState::Cancelling, "preempt", &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to cancel task 2: {e}"),
        };

        match store.create_task(TaskId(3), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 3: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(3),
            &[
                TaskState::Validating,
                TaskState::Queued,
                TaskState::Running,
                TaskState::Waiting,
            ],
            &clock,
        );

        match store.create_task(TaskId(4), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 4: {e}"),
        };
        match store.create_task(TaskId(5), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 5: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(5),
            &[
                TaskState::Validating,
                TaskState::Queued,
                TaskState::Running,
                TaskState::Succeeded,
            ],
            &clock,
        );

        let records = match store.recover(&clock) {
            Ok(r) => r,
            Err(e) => panic!("recover failed: {e}"),
        };
        assert_eq!(records.len(), 3);
        let ids: Vec<TaskId> = records.iter().map(|r| r.task_id).collect();
        assert_eq!(ids, vec![TaskId(1), TaskId(2), TaskId(3)]);

        let id = TaskId(1);
        let task = match store.get_task(id) {
            Ok(Some(t)) => t,
            _ => panic!("task {id:?} not found"),
        };
        assert_eq!(task.state, TaskState::RecoveryRequired);
        assert_eq!(store.recovery_flag(id), Ok(Some(true)));
        let reason = match records.iter().find(|r| r.task_id == id) {
            Some(record) => &record.reason,
            None => panic!("no recovery record for task {id:?}"),
        };
        assert_eq!(reason, "crash recovery: execution in-flight at crash");

        let id = TaskId(2);
        let task = match store.get_task(id) {
            Ok(Some(t)) => t,
            _ => panic!("task {id:?} not found"),
        };
        assert_eq!(task.state, TaskState::RecoveryRequired);
        assert_eq!(store.recovery_flag(id), Ok(Some(true)));
        let reason = match records.iter().find(|r| r.task_id == id) {
            Some(record) => &record.reason,
            None => panic!("no recovery record for task {id:?}"),
        };
        assert_eq!(
            reason,
            "crash recovery: cancellation effect uncertain at crash"
        );

        let task = match store.get_task(TaskId(3)) {
            Ok(Some(t)) => t,
            _ => panic!("task 3 not found"),
        };
        assert_eq!(task.state, TaskState::Failed);
        assert_eq!(store.recovery_flag(TaskId(3)), Ok(Some(true)));

        // Untouched states are left alone.
        let task = match store.get_task(TaskId(4)) {
            Ok(Some(t)) => t,
            _ => panic!("task 4 not found"),
        };
        assert_eq!(task.state, TaskState::Created);
        assert_eq!(store.recovery_flag(TaskId(4)), Ok(Some(false)));

        let task = match store.get_task(TaskId(5)) {
            Ok(Some(t)) => t,
            _ => panic!("task 5 not found"),
        };
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(store.recovery_flag(TaskId(5)), Ok(Some(false)));

        let required = match store.list_recovery_required() {
            Ok(ids) => ids,
            Err(e) => panic!("failed to list recovery-required tasks: {e}"),
        };
        assert_eq!(required, vec![TaskId(1), TaskId(2), TaskId(3)]);
    }

    #[test]
    fn recover_is_idempotent() {
        let mut store = open_test_store(32);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(1),
            &[TaskState::Validating, TaskState::Queued, TaskState::Running],
            &clock,
        );

        let first = match store.recover(&clock) {
            Ok(r) => r,
            Err(e) => panic!("first recover failed: {e}"),
        };
        assert_eq!(first.len(), 1);
        let journal_before = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t.journal.len(),
            _ => panic!("task not found"),
        };

        let second = match store.recover(&clock) {
            Ok(r) => r,
            Err(e) => panic!("second recover failed: {e}"),
        };
        assert!(
            second.is_empty(),
            "second recovery pass must record nothing"
        );

        let journal_after = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t.journal.len(),
            _ => panic!("task not found"),
        };
        assert_eq!(
            journal_after, journal_before,
            "idempotent recovery must not journal again"
        );
        assert_eq!(store.recovery_flag(TaskId(1)), Ok(Some(true)));
    }

    #[test]
    fn recover_leaves_terminal_states_alone() {
        let mut store = open_test_store(33);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(1),
            &[
                TaskState::Validating,
                TaskState::Queued,
                TaskState::Running,
                TaskState::Succeeded,
            ],
            &clock,
        );

        let records = match store.recover(&clock) {
            Ok(r) => r,
            Err(e) => panic!("recover failed: {e}"),
        };
        assert!(records.is_empty());
        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(store.recovery_flag(TaskId(1)), Ok(Some(false)));
    }

    #[test]
    fn recovery_flag_cleared_when_acted_on() {
        let mut store = open_test_store(34);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };
        advance_through(
            &mut store,
            TaskId(1),
            &[TaskState::Validating, TaskState::Queued, TaskState::Running],
            &clock,
        );
        match store.recover(&clock) {
            Ok(r) => assert_eq!(r.len(), 1),
            Err(e) => panic!("recover failed: {e}"),
        };
        assert_eq!(store.recovery_flag(TaskId(1)), Ok(Some(true)));

        // Acting on the flagged task clears the flag.
        match store.transition(
            TaskId(1),
            TaskState::Queued,
            "requeue after recovery",
            &clock,
        ) {
            Ok(_) => {}
            Err(e) => panic!("failed to requeue recovered task: {e}"),
        };
        let task = match store.get_task(TaskId(1)) {
            Ok(Some(t)) => t,
            _ => panic!("task not found"),
        };
        assert_eq!(task.state, TaskState::Queued);
        assert_eq!(store.recovery_flag(TaskId(1)), Ok(Some(false)));
    }

    #[test]
    fn recovery_required_list_empty_when_none() {
        let mut store = open_test_store(35);
        let clock = FakeClock::new(1000);
        match store.create_task(TaskId(1), &clock) {
            Ok(_) => {}
            Err(e) => panic!("failed to create task 1: {e}"),
        };

        let records = match store.recover(&clock) {
            Ok(r) => r,
            Err(e) => panic!("recover failed: {e}"),
        };
        assert!(records.is_empty());

        let required = match store.list_recovery_required() {
            Ok(ids) => ids,
            Err(e) => panic!("failed to list recovery-required tasks: {e}"),
        };
        assert!(required.is_empty());
    }
}
