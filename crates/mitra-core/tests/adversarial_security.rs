//! Adversarial security tests for the Stage 1A foundation.
//!
//! These tests challenge security invariants: default-deny, receipt separation,
//! lifecycle integrity, cancellation safety, configuration validation, and
//! error propagation. They document behavior that is already specified by the
//! implementation; they do not invent new requirements. If a test fails, the
//! invariant it guards is broken.

use std::sync::Arc;

use mitra_core::{
    lifecycle::{CancellationOutcome, FakeClock, Task, TaskId, TaskState, TaskTable},
    permission::{
        ActionId, Decision, DenyAllPolicy, PermissionContext, PermissionGateway, ReceiptId,
        ResourceScope, RestrictedPolicy, RevocationStore,
    },
};

/// A revoked consent receipt must deny *every* decision that references it,
/// not merely the first decision after revocation.
#[test]
fn revoked_consent_denies_all_subsequent_decisions() {
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(
        ActionId("file:read".into()),
        ResourceScope("file:/tmp/note.txt".into()),
    );
    let gateway = PermissionGateway::new(policy, revocation.clone());
    let ctx = PermissionContext {
        actor: "bob".into(),
        capability: "read".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: Some(ReceiptId(9)),
    };

    // First decision is allowed (consent not yet revoked).
    let first = match gateway.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &ctx,
    ) {
        Ok(d) => d,
        Err(e) => panic!("unexpected error on first decision: {e:?}"),
    };
    assert!(first.is_allowed());

    // Revoke the consent receipt.
    match gateway.revoke(&ReceiptId(9)) {
        Ok(()) => {}
        Err(err) => panic!("unexpected error on revoke: {err}"),
    }

    // Every subsequent decision using the revoked consent must be denied.
    for _ in 0..5 {
        let decision = match gateway.decide(
            &ActionId("file:read".into()),
            &ResourceScope("file:/tmp/note.txt".into()),
            &ctx,
        ) {
            Ok(d) => d,
            Err(e) => panic!("unexpected error on revoked-consent decision: {e:?}"),
        };
        assert!(!decision.is_allowed());
        assert!(matches!(decision, Decision::Denied { .. }));
    }
}

/// Passing a decision receipt ID as `consent_receipt_id` must not authorize
/// anything by itself. Revoking that ID must cause denial (fail-closed).
#[test]
fn decision_receipt_id_as_consent_receipt_does_not_bypass() {
    let revocation = Arc::new(RevocationStore::new());
    let gateway = PermissionGateway::new(DenyAllPolicy, revocation.clone());
    let ctx = PermissionContext {
        actor: "mallory".into(),
        capability: "read".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };

    // Make a decision to generate a decision receipt.
    let decision = match gateway.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &ctx,
    ) {
        Ok(d) => d,
        Err(e) => panic!("unexpected error on initial decision: {e:?}"),
    };
    let decision_receipt_id = decision.receipt().id;

    // Revoke that decision receipt ID.
    match gateway.revoke(&decision_receipt_id) {
        Ok(()) => {}
        Err(err) => panic!("unexpected error on revoke: {err}"),
    }

    // Reuse the same ID as consent_receipt_id: must be denied (fail-closed).
    let confused_ctx = PermissionContext {
        actor: "mallory".into(),
        capability: "read".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: Some(decision_receipt_id),
    };
    let confused = match gateway.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &confused_ctx,
    ) {
        Ok(d) => d,
        Err(e) => panic!("unexpected error on confused-deputy decision: {e:?}"),
    };
    assert!(!confused.is_allowed());
    assert!(matches!(confused, Decision::Denied { .. }));
}

/// Canceling a task in `Created` state transitions to `Cancelling`, then
/// acknowledging completes cancellation to `Cancelled`.
#[test]
fn cancellation_before_task_start() {
    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(1), &clock);
    assert_eq!(task.state, TaskState::Created);

    let outcome = match task.request_cancellation("preempt", &clock) {
        Ok(o) => o,
        Err(e) => panic!("unexpected error on request_cancellation: {e:?}"),
    };
    assert!(matches!(outcome, CancellationOutcome::Transitioned(_)));
    assert_eq!(task.state, TaskState::Cancelling);

    match task.acknowledge_cancellation(false, "done", &clock) {
        Ok(_) => {}
        Err(e) => panic!("unexpected error on acknowledge_cancellation: {e:?}"),
    }
    assert_eq!(task.state, TaskState::Cancelled);
}

/// Canceling a `Running` task transitions to `Cancelling`; acknowledging with
/// an uncertain effect moves to `RecoveryRequired`.
#[test]
fn cancellation_during_execution() {
    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(1), &clock);
    match task.transition(TaskState::Validating, "x", &clock) {
        Ok(_) => {}
        Err(e) => panic!("unexpected error on transition to Validating: {e:?}"),
    }
    match task.transition(TaskState::Queued, "x", &clock) {
        Ok(_) => {}
        Err(e) => panic!("unexpected error on transition to Queued: {e:?}"),
    }
    match task.transition(TaskState::Running, "start", &clock) {
        Ok(_) => {}
        Err(e) => panic!("unexpected error on transition to Running: {e:?}"),
    }
    assert_eq!(task.state, TaskState::Running);

    let outcome = match task.request_cancellation("stop", &clock) {
        Ok(o) => o,
        Err(e) => panic!("unexpected error on request_cancellation: {e:?}"),
    };
    assert!(matches!(outcome, CancellationOutcome::Transitioned(_)));
    assert_eq!(task.state, TaskState::Cancelling);

    match task.acknowledge_cancellation(true, "uncertain", &clock) {
        Ok(_) => {}
        Err(e) => panic!("unexpected error on acknowledge_cancellation: {e:?}"),
    }
    assert_eq!(task.state, TaskState::RecoveryRequired);
}

/// Permission and lifecycle errors propagate as `Err`, never panic, and leave
/// state unchanged.
#[test]
fn error_propagates_through_gateway_and_lifecycle() {
    let gateway = PermissionGateway::new(DenyAllPolicy, Arc::new(RevocationStore::new()));
    let bad_ctx = PermissionContext {
        actor: "".into(),
        capability: "write".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };
    let result = gateway.decide(
        &ActionId("file:write".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &bad_ctx,
    );
    assert!(result.is_err());

    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(1), &clock);
    let before = task.state;
    let result = task.transition(TaskState::Running, "skip", &clock);
    assert!(result.is_err());
    assert_eq!(task.state, before);
}

/// Reusing a previously seen decision receipt ID as consent must not authorize
/// a different action/scope — receipts are bound to their original decision.
#[test]
fn receipt_replay_does_not_authorize_different_action() {
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(
        ActionId("file:read".into()),
        ResourceScope("file:/tmp/note.txt".into()),
    );
    let gateway = PermissionGateway::new(policy, revocation.clone());
    let ctx = PermissionContext {
        actor: "bob".into(),
        capability: "read".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };

    // Generate a decision receipt for file:read.
    let decision = match gateway.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &ctx,
    ) {
        Ok(d) => d,
        Err(e) => panic!("unexpected error on initial decision: {e:?}"),
    };
    assert!(decision.is_allowed());
    let replay_id = decision.receipt().id;

    // Attempt to reuse that receipt ID as consent for file:delete — must fail.
    let confused_ctx = PermissionContext {
        actor: "bob".into(),
        capability: "delete".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: Some(replay_id),
    };
    let confused = match gateway.decide(
        &ActionId("file:delete".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &confused_ctx,
    ) {
        Ok(d) => d,
        Err(e) => panic!("unexpected error on replay decision: {e:?}"),
    };
    assert!(!confused.is_allowed());
    assert!(matches!(confused, Decision::Denied { .. }));
}

/// Concurrent authorization decisions through the same gateway must not
/// corrupt receipt IDs or produce duplicate IDs.
#[test]
fn concurrent_authorization_decision_ids_unique() {
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(
        ActionId("file:read".into()),
        ResourceScope("file:/tmp/note.txt".into()),
    );
    let gateway = PermissionGateway::new(policy, revocation);
    let gateway = std::sync::Arc::new(gateway);

    let mut handles = Vec::new();
    for i in 0..8 {
        let g = gateway.clone();
        handles.push(std::thread::spawn(move || {
            let ctx = PermissionContext {
                actor: format!("user-{i}"),
                capability: "read".into(),
                target: "file:/tmp/note.txt".into(),
                expiry_ms: None,
                consent_receipt_id: None,
            };
            match g.decide(
                &ActionId("file:read".into()),
                &ResourceScope("file:/tmp/note.txt".into()),
                &ctx,
            ) {
                Ok(d) => Some(d.receipt().id),
                Err(_) => None,
            }
        }));
    }
    let mut ids = std::collections::HashSet::new();
    for handle in handles {
        match handle.join() {
            Ok(Some(id)) => {
                assert!(ids.insert(id), "duplicate receipt ID generated");
            }
            Ok(None) => panic!("concurrent decision returned error"),
            Err(panic_info) => panic!("thread panicked: {:?}", panic_info),
        }
    }
    assert_eq!(ids.len(), 8, "expected 8 unique receipt IDs");
}

/// Inserting a task with a duplicate ID into TaskTable must replace, not
/// silently accumulate — second insert returns the previous task.
#[test]
fn duplicate_task_id_replaces_previous() {
    let clock = FakeClock::new(0);
    let mut table = TaskTable::new();
    let task1 = Task::new(TaskId(7), &clock);
    let returned = table.insert(task1);
    assert!(returned.is_none(), "first insert should return None");

    let task2 = Task::new(TaskId(7), &clock);
    let returned = table.insert(task2);
    let previous = match returned {
        Some(t) => t,
        None => panic!("second insert should return the previous task"),
    };
    assert_eq!(previous.id, TaskId(7));
    assert_eq!(
        table.len(),
        1,
        "table should still contain exactly one entry"
    );
}

/// Acknowledging cancellation when not in `Cancelling` state must return an
/// error and leave state unchanged.
#[test]
fn acknowledge_cancellation_without_cancelling_rejected() {
    let clock = FakeClock::new(0);
    let mut task = Task::new(TaskId(1), &clock);
    let before = task.state;
    let result = task.acknowledge_cancellation(false, "spurious", &clock);
    assert!(result.is_err());
    assert_eq!(task.state, before);
}
