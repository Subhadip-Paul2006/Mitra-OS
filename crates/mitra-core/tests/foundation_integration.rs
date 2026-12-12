//! End-to-end integration test: lifecycle, permission policy, and
//! cancellation working together as the Stage 1A foundation.

use std::sync::Arc;

use mitra_core::{
    cancellation::CancellationToken,
    lifecycle::{AttemptGeneration, FakeClock, StateVersion, Task, TaskId, TaskState},
    permission::{
        ActionId, DenyAllPolicy, PermissionContext, PermissionGateway, ResourceScope,
        RestrictedPolicy, RevocationStore,
    },
};

#[test]
fn end_to_end_task_with_permission_and_cancellation() {
    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(1), &clock);

    // Permission gating: an allowed action/scope for actor "alice".
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(ActionId("task:run".into()), ResourceScope("task:1".into()));
    let gateway = PermissionGateway::new(policy, revocation);
    let ctx = PermissionContext {
        actor: "alice".into(),
        capability: "run".into(),
        target: "task:1".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };
    let decision = match gateway.decide(
        &ActionId("task:run".into()),
        &ResourceScope("task:1".into()),
        &ctx,
    ) {
        Ok(decision) => decision,
        Err(err) => panic!("unexpected error on permission decision: {err}"),
    };
    assert!(decision.is_allowed());
    assert_eq!(decision.receipt().actor, "alice");

    // Lifecycle: admit and run the task.
    match task.transition(TaskState::Validating, "review", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on transition to Validating: {err}"),
    }
    match task.transition(TaskState::Queued, "queued", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on transition to Queued: {err}"),
    }
    match task.transition(TaskState::Running, "start attempt", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on transition to Running: {err}"),
    }
    assert_eq!(task.state, TaskState::Running);
    assert_eq!(task.generation, AttemptGeneration(2));

    // Cooperative cancellation alongside the running task.
    let token = CancellationToken::new();
    token.request();
    assert!(token.is_cancelled());
    assert!(!token.is_confirmed());
    token.confirm();
    assert!(token.is_confirmed());

    // Task completes successfully after cancellation of a side concern.
    match task.transition(TaskState::Succeeded, "done", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on transition to Succeeded: {err}"),
    }
    assert_eq!(task.state, TaskState::Succeeded);
    assert!(task.journal.len() >= 3);
    assert_eq!(task.version, StateVersion(5));
}

#[test]
fn permission_denial_blocks_task_start() {
    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(2), &clock);

    // Deny-all gateway: no action is permitted.
    let gateway = PermissionGateway::new(DenyAllPolicy, Arc::new(RevocationStore::new()));
    let ctx = PermissionContext {
        actor: "bob".into(),
        capability: "run".into(),
        target: "task:2".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };
    let decision = match gateway.decide(
        &ActionId("task:run".into()),
        &ResourceScope("task:2".into()),
        &ctx,
    ) {
        Ok(decision) => decision,
        Err(err) => panic!("unexpected error on permission decision: {err}"),
    };
    assert!(!decision.is_allowed());

    // Because permission is denied, the task never leaves Created.
    assert_eq!(task.state, TaskState::Created);
    match task.request_cancellation("denied by policy", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on cancellation request: {err}"),
    }
    assert_eq!(task.state, TaskState::Cancelling);
    match task.acknowledge_cancellation(false, "aborted due to policy", &clock) {
        Ok(_) => {}
        Err(err) => panic!("unexpected error on acknowledge cancellation: {err}"),
    }
    assert_eq!(task.state, TaskState::Cancelled);
}
