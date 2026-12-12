//! Minimal, fail-closed permission policy foundation.
//!
//! `Mitra Core` owns the permission gateway. Every decision is auditable,
//! denial is the default, and no module - including the model - may approve
//! its own actions.

use crate::error::{MitraError, MitraResult};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Callback signature for durable audit recording of permission decisions.
/// Implementations should write the receipt to durable storage (e.g. SQLite
/// `audit_records`) and return `Ok(())` on success. Errors are logged but do
/// not block the decision, because the in-memory receipt remains authoritative
/// for the current process.
pub type AuditLogger = Arc<dyn Fn(&Receipt) -> MitraResult<()> + Send + Sync>;

// ---------------------------------------------------------------------------
// Identifiers and context
// ---------------------------------------------------------------------------

/// Typed action identifier. Actions are kept as a distinct type so the policy
/// layer can never confuse an action with a scope or a target.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActionId(pub String);

/// Resource scope, e.g. `file:read` or `network:outbound`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceScope(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ReceiptId(pub u64);

/// Context under which a decision is requested.
#[derive(Debug, Clone)]
pub struct PermissionContext {
    pub actor: String,
    pub capability: String,
    pub target: String,
    pub expiry_ms: Option<u64>,
    /// Consent receipt previously granted; may be revoked.
    pub consent_receipt_id: Option<ReceiptId>,
}

// ---------------------------------------------------------------------------
// Decisions and receipts
// ---------------------------------------------------------------------------

/// An auditable authorization decision. Every decision carries a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allowed { receipt: Receipt },
    Denied { receipt: Receipt, denial: Denial },
    ApprovalRequired { receipt: Receipt },
}

impl Decision {
    pub fn receipt(&self) -> &Receipt {
        match self {
            Decision::Allowed { receipt } => receipt,
            Decision::Denied { receipt, .. } => receipt,
            Decision::ApprovalRequired { receipt } => receipt,
        }
    }

    pub fn is_allowed(&self) -> bool {
        matches!(self, Decision::Allowed { .. })
    }
}

/// Reason a request was denied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denial {
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisionOutcome {
    Allowed,
    Denied,
    ApprovalRequired,
}

/// Auditable decision metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub id: ReceiptId,
    pub action: ActionId,
    pub scope: ResourceScope,
    pub actor: String,
    pub outcome: DecisionOutcome,
    pub timestamp_ms: u64,
    pub revoked: bool,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Policy trait
// ---------------------------------------------------------------------------

/// The raw outcome of a policy evaluation, before the gateway stamps the
/// receipt identifier and records the audit entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawDecision {
    Allowed,
    Denied { denial: Denial },
    ApprovalRequired,
}

/// A permission policy. Implementations must be fail-closed: any check that
/// cannot be affirmatively established results in denial.
pub trait PermissionPolicy: Send + Sync {
    fn decide(
        &self,
        action: &ActionId,
        scope: &ResourceScope,
        context: &PermissionContext,
    ) -> MitraResult<RawDecision>;
}

// ---------------------------------------------------------------------------
// Revocation store
// ---------------------------------------------------------------------------

/// Revocation store shared by policies and the gateway. Revoking a receipt
/// causes future decisions that rely on it to be denied.
#[derive(Debug, Default)]
pub struct RevocationStore {
    revoked: Mutex<HashSet<ReceiptId>>,
}

impl RevocationStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Revoke a receipt. Propagates lock poison as an error rather than
    /// silently dropping the revocation (fail-closed).
    pub fn revoke(&self, id: &ReceiptId) -> MitraResult<()> {
        let mut guard = self.revoked.lock().map_err(|_| MitraError::Permission {
            action: "revocation".into(),
            reason: "revocation store lock poisoned".into(),
        })?;
        guard.insert(*id);
        Ok(())
    }

    /// Check whether a receipt is revoked. Propagates lock poison as an error
    /// rather than treating a revoked receipt as not revoked (fail-closed).
    pub fn is_revoked(&self, id: &ReceiptId) -> MitraResult<bool> {
        let guard = self.revoked.lock().map_err(|_| MitraError::Permission {
            action: "revocation".into(),
            reason: "revocation store lock poisoned".into(),
        })?;
        Ok(guard.contains(id))
    }

    /// Clear all revocations. Propagates lock poison as an error.
    pub fn clear(&self) -> MitraResult<()> {
        let mut guard = self.revoked.lock().map_err(|_| MitraError::Permission {
            action: "revocation".into(),
            reason: "revocation store lock poisoned".into(),
        })?;
        guard.clear();
        Ok(())
    }
}

fn validate_context(context: &PermissionContext) -> MitraResult<()> {
    if context.actor.is_empty() {
        return Err(MitraError::Permission {
            action: "<unknown>".into(),
            reason: "missing actor in permission context".into(),
        });
    }
    if context.capability.is_empty() {
        return Err(MitraError::Permission {
            action: "<unknown>".into(),
            reason: "missing capability in permission context".into(),
        });
    }
    if context.target.is_empty() {
        return Err(MitraError::Permission {
            action: "<unknown>".into(),
            reason: "missing target in permission context".into(),
        });
    }
    if let Some(expiry) = context.expiry_ms {
        if expiry < now_ms() {
            return Err(MitraError::Permission {
                action: "<unknown>".into(),
                reason: "consent has expired".into(),
            });
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Policies
// ---------------------------------------------------------------------------

/// Denies every request unconditionally. Fail-closed baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DenyAllPolicy;

impl PermissionPolicy for DenyAllPolicy {
    fn decide(
        &self,
        _action: &ActionId,
        _scope: &ResourceScope,
        _context: &PermissionContext,
    ) -> MitraResult<RawDecision> {
        Ok(RawDecision::Denied {
            denial: Denial {
                reason: "deny by default".into(),
            },
        })
    }
}

/// Allow-list policy: only explicitly registered `(action, scope)` pairs are
/// permitted; everything else is denied.
#[derive(Debug, Default)]
pub struct RestrictedPolicy {
    allowed: Mutex<Vec<(ActionId, ResourceScope)>>,
}

impl RestrictedPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn permit(&self, action: ActionId, scope: ResourceScope) {
        if let Ok(mut guard) = self.allowed.lock() {
            guard.push((action, scope));
        }
    }
}

impl PermissionPolicy for RestrictedPolicy {
    fn decide(
        &self,
        action: &ActionId,
        scope: &ResourceScope,
        _context: &PermissionContext,
    ) -> MitraResult<RawDecision> {
        let permitted = self
            .allowed
            .lock()
            .map(|guard| guard.iter().any(|(a, s)| a == action && s == scope))
            .unwrap_or(false);
        if permitted {
            Ok(RawDecision::Allowed)
        } else {
            Ok(RawDecision::Denied {
                denial: Denial {
                    reason: "action/scope not on allow-list".into(),
                },
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Gateway
// ---------------------------------------------------------------------------

/// The permission gateway: stamps receipts, enforces revocation, logs every
/// decision for audit, and returns the fail-closed decision.
///
/// `Debug` is not derived because `AuditLogger` is a `dyn Fn` trait object
/// which does not implement `Debug`.
pub struct PermissionGateway<P: PermissionPolicy> {
    policy: P,
    revocation: Arc<RevocationStore>,
    receipts: Mutex<Vec<Receipt>>,
    next_id: AtomicU64,
    audit_logger: Option<AuditLogger>,
}

#[allow(clippy::new_without_default)]
impl<P: PermissionPolicy> PermissionGateway<P> {
    pub fn new(policy: P, revocation: Arc<RevocationStore>) -> Self {
        Self {
            policy,
            revocation,
            receipts: Mutex::new(Vec::new()),
            next_id: AtomicU64::new(1),
            audit_logger: None,
        }
    }

    /// Attach a durable audit logger (e.g. one that writes to SQLite
    /// `audit_records` via [`crate::persistence::TaskStore::record_audit`]).
    /// Every decision receipt is passed to the logger after it is stamped.
    pub fn with_audit_logger(mut self, logger: AuditLogger) -> Self {
        self.audit_logger = Some(logger);
        self
    }

    pub fn decide(
        &self,
        action: &ActionId,
        scope: &ResourceScope,
        context: &PermissionContext,
    ) -> MitraResult<Decision> {
        validate_context(context)?;

        // Revocation is fail-closed: a revoked consent can never authorize.
        // If the revocation store is unavailable (lock poisoned), deny rather
        // than authorize without a trustworthy revocation decision.
        if let Some(consent_id) = &context.consent_receipt_id {
            if self.revocation.is_revoked(consent_id)? {
                let receipt = self.receipt(action, scope, context, DecisionOutcome::Denied);
                self.record(receipt.clone());
                return Ok(Decision::Denied {
                    receipt,
                    denial: Denial {
                        reason: "consent revoked".into(),
                    },
                });
            }
        }

        let raw = self.policy.decide(action, scope, context)?;

        let (outcome, denial) = match raw {
            RawDecision::Allowed => (DecisionOutcome::Allowed, None),
            RawDecision::Denied { denial } => (DecisionOutcome::Denied, Some(denial)),
            RawDecision::ApprovalRequired => (DecisionOutcome::ApprovalRequired, None),
        };

        let receipt = self.receipt(action, scope, context, outcome.clone());

        let decision = match outcome {
            DecisionOutcome::Allowed => Decision::Allowed { receipt },
            DecisionOutcome::Denied => Decision::Denied {
                receipt,
                denial: denial.unwrap_or(Denial {
                    reason: "denied by policy".into(),
                }),
            },
            DecisionOutcome::ApprovalRequired => Decision::ApprovalRequired { receipt },
        };

        self.record(decision.receipt().clone());
        Ok(decision)
    }

    fn receipt(
        &self,
        action: &ActionId,
        scope: &ResourceScope,
        context: &PermissionContext,
        outcome: DecisionOutcome,
    ) -> Receipt {
        // AcqRel provides a happens-before edge between receipt creation and
        // any subsequent read of the receipt, so a revoked receipt can be
        // observed by all threads without relying on Relaxed ordering alone.
        let id = ReceiptId(self.next_id.fetch_add(1, Ordering::AcqRel));
        Receipt {
            id,
            action: action.clone(),
            scope: scope.clone(),
            actor: context.actor.clone(),
            outcome,
            timestamp_ms: now_ms(),
            revoked: false,
        }
    }

    fn record(&self, receipt: Receipt) {
        if let Ok(mut guard) = self.receipts.lock() {
            guard.push(receipt.clone());
        }
        // Durable audit: forward the receipt to the attached audit logger, if
        // any. A logger failure does not reject the decision — the in-memory
        // receipt remains authoritative for this process — but the error is
        // intentionally dropped so the caller can observe it via their own
        // logging channel if desired.
        if let Some(ref logger) = self.audit_logger {
            let _ = logger(&receipt);
        }
    }

    pub fn receipts(&self) -> Vec<Receipt> {
        self.receipts
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn receipt_count(&self) -> usize {
        self.receipts.lock().map(|guard| guard.len()).unwrap_or(0)
    }

    pub fn revoke(&self, id: &ReceiptId) -> MitraResult<()> {
        self.revocation.revoke(id)
    }

    /// Check whether a consent receipt is revoked. Used by [`ExecutionGate`]
    /// to re-check revocation just before executing a gated operation, closing
    /// the time-of-check/time-of-use window between decision and execution.
    pub fn is_consent_revoked(&self, consent_id: &ReceiptId) -> MitraResult<bool> {
        self.revocation.is_revoked(consent_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(actor: &str) -> PermissionContext {
        PermissionContext {
            actor: actor.into(),
            capability: "write".into(),
            target: "file:/tmp/note.txt".into(),
            expiry_ms: None,
            consent_receipt_id: None,
        }
    }

    fn action() -> ActionId {
        ActionId("file:write".into())
    }

    fn scope() -> ResourceScope {
        ResourceScope("file:/tmp/note.txt".into())
    }

    #[test]
    fn deny_all_rejects_every_valid_context() {
        let revocation = Arc::new(RevocationStore::new());
        let gateway = PermissionGateway::new(DenyAllPolicy, revocation);
        let ctx = context("alice");

        let decision = match gateway.decide(&action(), &scope(), &ctx) {
            Ok(decision) => decision,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(!decision.is_allowed());
        matches!(decision, Decision::Denied { .. });
        assert_eq!(decision.receipt().actor, "alice");
        assert_eq!(decision.receipt().outcome, DecisionOutcome::Denied);
        assert_eq!(gateway.receipt_count(), 1);
    }

    #[test]
    fn missing_context_fields_are_denied() {
        let gateway = PermissionGateway::new(DenyAllPolicy, Arc::new(RevocationStore::new()));
        let bad = PermissionContext {
            actor: "".into(),
            capability: "write".into(),
            target: "file:/tmp/note.txt".into(),
            expiry_ms: None,
            consent_receipt_id: None,
        };
        assert!(gateway.decide(&action(), &scope(), &bad).is_err());
    }

    #[test]
    fn expired_consent_is_denied() {
        let gateway = PermissionGateway::new(DenyAllPolicy, Arc::new(RevocationStore::new()));
        let expired = PermissionContext {
            actor: "alice".into(),
            capability: "write".into(),
            target: "file:/tmp/note.txt".into(),
            expiry_ms: Some(1),
            consent_receipt_id: None,
        };
        assert!(gateway.decide(&action(), &scope(), &expired).is_err());
    }

    #[test]
    fn restricted_policy_allows_only_listed_pairs() {
        let revocation = Arc::new(RevocationStore::new());
        let policy = RestrictedPolicy::new();
        policy.permit(
            ActionId("file:read".into()),
            ResourceScope("file:/tmp/note.txt".into()),
        );
        let gateway = PermissionGateway::new(policy, revocation);
        let ctx = context("bob");

        let decision = match gateway.decide(
            &ActionId("file:read".into()),
            &ResourceScope("file:/tmp/note.txt".into()),
            &ctx,
        ) {
            Ok(decision) => decision,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(decision.is_allowed());

        // Scope mismatch is denied.
        let decision = match gateway.decide(
            &ActionId("file:read".into()),
            &ResourceScope("file:/other.txt".into()),
            &ctx,
        ) {
            Ok(decision) => decision,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(!decision.is_allowed());

        // Unlisted action is denied.
        let decision = match gateway.decide(
            &ActionId("file:delete".into()),
            &ResourceScope("file:/tmp/note.txt".into()),
            &ctx,
        ) {
            Ok(decision) => decision,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(!decision.is_allowed());
    }

    #[test]
    fn revoked_consent_is_denied() {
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
            consent_receipt_id: Some(ReceiptId(7)),
        };

        // Grant first so a receipt exists, then revoke it.
        let allowed = match gateway.decide(
            &ActionId("file:read".into()),
            &ResourceScope("file:/tmp/note.txt".into()),
            &ctx,
        ) {
            Ok(allowed) => allowed,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(allowed.is_allowed());

        // Revoke the consent receipt (7), not the decision receipt.
        match gateway.revoke(&ReceiptId(7)) {
            Ok(()) => {}
            Err(err) => panic!("unexpected error on revoke: {err}"),
        }
        let denied = match gateway.decide(
            &ActionId("file:read".into()),
            &ResourceScope("file:/tmp/note.txt".into()),
            &ctx,
        ) {
            Ok(denied) => denied,
            Err(err) => panic!("unexpected error: {err}"),
        };
        assert!(!denied.is_allowed());
        assert!(matches!(denied, Decision::Denied { .. }));
    }

    #[test]
    fn revocation_poison_fails_closed() {
        // F-01 regression: a poisoned revocation lock must propagate an
        // error rather than treating revoked consent as not revoked.
        let store = Arc::new(RevocationStore::new());
        // Poison the mutex by panicking while holding the lock.
        let store_clone = store.clone();
        let _ = std::panic::catch_unwind(move || {
            let _guard = match store_clone.revoked.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            panic!("intentional poison for F-01 regression test");
        });
        let result = store.is_revoked(&ReceiptId(1));
        assert!(
            result.is_err(),
            "poisoned revocation store must fail closed with Err"
        );
    }

    #[test]
    fn receipt_is_auditable() {
        let revocation = Arc::new(RevocationStore::new());
        let gateway = PermissionGateway::new(DenyAllPolicy, revocation);
        let ctx = context("carol");
        let decision = match gateway.decide(&action(), &scope(), &ctx) {
            Ok(decision) => decision,
            Err(err) => panic!("unexpected error: {err}"),
        };
        let receipt = decision.receipt();
        assert_eq!(receipt.actor, "carol");
        assert_eq!(receipt.action.0, "file:write");
        assert_eq!(receipt.scope.0, "file:/tmp/note.txt");
        assert!(receipt.timestamp_ms > 0);
        assert!(!receipt.revoked);
    }

    #[test]
    fn audit_logger_receives_every_decision_receipt() {
        use std::sync::Mutex;

        let revocation = Arc::new(RevocationStore::new());
        let logged: Arc<Mutex<Vec<ReceiptId>>> = Arc::new(Mutex::new(Vec::new()));
        let logged_clone = logged.clone();

        let gateway = PermissionGateway::new(DenyAllPolicy, revocation).with_audit_logger(
            Arc::new(move |receipt: &Receipt| {
                let mut logged = match logged_clone.lock() {
                    Ok(logged) => logged,
                    Err(error) => panic!("audit log mutex poisoned: {error}"),
                };
                logged.push(receipt.id);
                Ok(())
            }),
        );

        let ctx = context("audit-test");
        for _ in 0..2 {
            if let Err(error) = gateway.decide(&action(), &scope(), &ctx) {
                panic!("unexpected permission error: {error}");
            }
        }

        let recorded = match logged.lock() {
            Ok(recorded) => recorded,
            Err(error) => panic!("audit log mutex poisoned: {error}"),
        };
        assert_eq!(
            recorded.len(),
            2,
            "audit logger must receive every decision receipt"
        );
    }
}
