//! Execution gate: no synthetic operation runs without an allowed permission
//! decision.
//!
//! The gate wraps a [`PermissionGateway`] and runs a synthetic operation only
//! when the gateway returns `Decision::Allowed`. Denied and
//! `ApprovalRequired` decisions reject the operation before any work runs,
//! enforcing the fail-closed execution boundary (finding F-02).
//!
//! Synthetic operations are caller-supplied closures that perform in-memory
//! work only. The gate performs no real command execution, filesystem access,
//! or network access itself.

use crate::error::MitraResult;
use crate::permission::{
    ActionId, Decision, PermissionContext, PermissionGateway, PermissionPolicy, ResourceScope,
};

/// Outcome of a gated execution attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateOutcome {
    /// The operation ran to completion.
    Executed,
    /// The operation was not run because the decision was not `Allowed`.
    NotPermitted,
    /// The operation was not run because consent was revoked between the
    /// permission decision and execution start. This closes the TOCTOU
    /// window: the gateway's `decide()` is re-checked for revocation just
    /// before the operation runs.
    ConsentRevoked,
}

/// Fail-closed gate for synthetic operations.
pub struct ExecutionGate<P: PermissionPolicy> {
    gateway: PermissionGateway<P>,
}

#[allow(clippy::new_without_default)]
impl<P> ExecutionGate<P>
where
    P: PermissionPolicy,
{
    pub fn new(gateway: PermissionGateway<P>) -> Self {
        Self { gateway }
    }

    /// Decide through the gateway, then run `operation` only when the
    /// decision is `Allowed`.
    ///
    /// Returns the decision, the outcome, and the operation's output when it
    /// ran. When the decision is anything other than `Allowed`, the operation
    /// is not run and `output` is `None`.
    pub fn execute<O, F>(
        &self,
        action: &ActionId,
        scope: &ResourceScope,
        context: &PermissionContext,
        operation: F,
    ) -> MitraResult<(Decision, GateOutcome, Option<O>)>
    where
        F: FnOnce() -> O,
    {
        let decision = self.gateway.decide(action, scope, context)?;

        let (outcome, output) = match &decision {
            Decision::Allowed { receipt: _ } => {
                // Re-check consent revocation just before executing to close
                // the TOCTOU window between decision and operation start.
                if let Some(consent_id) = &context.consent_receipt_id {
                    if self.gateway.is_consent_revoked(consent_id)? {
                        (GateOutcome::ConsentRevoked, None)
                    } else {
                        (GateOutcome::Executed, Some(operation()))
                    }
                } else {
                    (GateOutcome::Executed, Some(operation()))
                }
            }
            _ => (GateOutcome::NotPermitted, None),
        };

        Ok((decision, outcome, output))
    }

    /// Borrow the underlying gateway, e.g. to inspect recorded receipts.
    pub fn gateway(&self) -> &PermissionGateway<P> {
        &self.gateway
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::permission::{DenyAllPolicy, ReceiptId, RestrictedPolicy, RevocationStore};

    use super::*;

    fn context(actor: &str) -> PermissionContext {
        PermissionContext {
            actor: actor.into(),
            capability: "run".into(),
            target: "synthetic-op".into(),
            expiry_ms: None,
            consent_receipt_id: None,
        }
    }

    fn action() -> ActionId {
        ActionId("synthetic:run".into())
    }

    fn scope() -> ResourceScope {
        ResourceScope("synthetic:op".into())
    }

    #[test]
    fn denied_operation_is_not_run() {
        let revocation = Arc::new(RevocationStore::new());
        let gateway = PermissionGateway::new(DenyAllPolicy, revocation);
        let gate = ExecutionGate::new(gateway);
        let mut ran = false;

        let (decision, outcome, output) =
            match gate.execute(&action(), &scope(), &context("alice"), || {
                ran = true;
                42u64
            }) {
                Ok(result) => result,
                Err(err) => panic!("unexpected error: {err}"),
            };

        assert!(!ran, "denied operation must not execute");
        assert!(!decision.is_allowed());
        assert_eq!(outcome, GateOutcome::NotPermitted);
        assert_eq!(output, None);
    }

    #[test]
    fn allowed_operation_runs_once() {
        let revocation = Arc::new(RevocationStore::new());
        let policy = RestrictedPolicy::new();
        policy.permit(
            ActionId("synthetic:run".into()),
            ResourceScope("synthetic:op".into()),
        );
        let gateway = PermissionGateway::new(policy, revocation);
        let gate = ExecutionGate::new(gateway);
        let mut runs = 0u64;

        let (decision, outcome, output) =
            match gate.execute(&action(), &scope(), &context("bob"), || {
                runs += 1;
                runs
            }) {
                Ok(result) => result,
                Err(err) => panic!("unexpected error: {err}"),
            };

        assert!(decision.is_allowed());
        assert_eq!(outcome, GateOutcome::Executed);
        assert_eq!(output, Some(1));
        assert_eq!(runs, 1, "allowed operation must run exactly once");
    }

    #[test]
    fn revoked_consent_blocks_execution() {
        let revocation = Arc::new(RevocationStore::new());
        let policy = RestrictedPolicy::new();
        policy.permit(
            ActionId("synthetic:run".into()),
            ResourceScope("synthetic:op".into()),
        );
        let gateway = PermissionGateway::new(policy, revocation.clone());
        let ctx = PermissionContext {
            actor: "carol".into(),
            capability: "run".into(),
            target: "synthetic:op".into(),
            expiry_ms: None,
            consent_receipt_id: Some(ReceiptId(3)),
        };
        let gate = ExecutionGate::new(gateway);

        let (decision, outcome, _) = match gate.execute(&action(), &scope(), &ctx, || 7) {
            Ok(result) => result,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(decision.is_allowed());
        assert_eq!(outcome, GateOutcome::Executed);

        match gate.gateway().revoke(&ReceiptId(3)) {
            Ok(()) => {}
            Err(err) => panic!("unexpected error on revoke: {err}"),
        };

        let mut ran = false;
        let (decision, outcome, output) = match gate.execute(&action(), &scope(), &ctx, || {
            ran = true;
        }) {
            Ok(result) => result,
            Err(err) => panic!("unexpected error: {err}"),
        };

        assert!(!ran, "revoked consent must block execution");
        assert!(!decision.is_allowed());
        assert_eq!(outcome, GateOutcome::NotPermitted);
        assert_eq!(output, None);
    }

    /// An `ApprovalRequired` decision must not execute the operation.
    #[test]
    fn approval_required_blocks_execution() {
        let revocation = Arc::new(RevocationStore::new());
        let gateway = PermissionGateway::new(ApprovalPolicy, revocation);
        let gate = ExecutionGate::new(gateway);
        let mut ran = false;

        let (decision, outcome, output) =
            match gate.execute(&action(), &scope(), &context("dave"), || {
                ran = true;
            }) {
                Ok(result) => result,
                Err(err) => panic!("unexpected error: {err}"),
            };

        assert!(!ran);
        assert!(!decision.is_allowed());
        assert_eq!(outcome, GateOutcome::NotPermitted);
        assert_eq!(output, None);
    }

    /// Policy that revokes consent during evaluation, simulating the TOCTOU
    /// race where consent is revoked between the gateway's `decide()` check
    /// and the execution gate's re-check.
    struct RevokingPolicy {
        revocation: Arc<RevocationStore>,
        to_revoke: ReceiptId,
    }

    impl PermissionPolicy for RevokingPolicy {
        fn decide(
            &self,
            _action: &ActionId,
            _scope: &ResourceScope,
            _context: &PermissionContext,
        ) -> MitraResult<crate::permission::RawDecision> {
            let _ = self.revocation.revoke(&self.to_revoke);
            Ok(crate::permission::RawDecision::Allowed)
        }
    }

    #[test]
    fn consent_revoked_after_decision_blocks_execution() {
        let revocation = Arc::new(RevocationStore::new());
        let policy = RevokingPolicy {
            revocation: revocation.clone(),
            to_revoke: ReceiptId(99),
        };
        let gateway = PermissionGateway::new(policy, revocation);
        let gate = ExecutionGate::new(gateway);
        let ctx = PermissionContext {
            actor: "eve".into(),
            capability: "run".into(),
            target: "synthetic:op".into(),
            expiry_ms: None,
            consent_receipt_id: Some(ReceiptId(99)),
        };
        let mut ran = false;

        let (decision, outcome, output) = match gate.execute(&action(), &scope(), &ctx, || {
            ran = true;
        }) {
            Ok(result) => result,
            Err(err) => panic!("unexpected error: {err}"),
        };

        assert!(
            decision.is_allowed(),
            "policy allowed, but re-check must block"
        );
        assert_eq!(outcome, GateOutcome::ConsentRevoked);
        assert_eq!(output, None);
        assert!(
            !ran,
            "operation must not execute when consent is revoked mid-gate"
        );
    }

    /// Test-only policy that always requires approval.
    #[allow(dead_code)]
    struct ApprovalPolicy;

    impl PermissionPolicy for ApprovalPolicy {
        fn decide(
            &self,
            _action: &ActionId,
            _scope: &ResourceScope,
            _context: &PermissionContext,
        ) -> MitraResult<crate::permission::RawDecision> {
            Ok(crate::permission::RawDecision::ApprovalRequired)
        }
    }
}
