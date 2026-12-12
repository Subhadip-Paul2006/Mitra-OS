//! Benchmarks for the permission gateway decision path.
//! Uses only std::time::Instant — no external benchmarking dependencies.

use mitra_core::permission::{
    ActionId, DenyAllPolicy, PermissionContext, PermissionGateway, ReceiptId, ResourceScope,
    RestrictedPolicy, RevocationStore,
};
use std::sync::Arc;
use std::time::Instant;

fn context() -> PermissionContext {
    PermissionContext {
        actor: "bench-actor".into(),
        capability: "file:read".into(),
        target: "file:/tmp/bench.txt".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    }
}

fn action() -> ActionId {
    ActionId("file:read".into())
}

fn scope() -> ResourceScope {
    ResourceScope("file:/tmp/bench.txt".into())
}

#[allow(dead_code)]
fn bench_deny_all_decisions() {
    let revocation = Arc::new(RevocationStore::new());
    let gateway = PermissionGateway::new(DenyAllPolicy, revocation);
    let ctx = context();
    let n = 10_000;

    let start = Instant::now();
    for _ in 0..n {
        match gateway.decide(&action(), &scope(), &ctx) {
            Ok(_) => {}
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    let elapsed = start.elapsed();

    println!(
        "deny_all: {} decisions in {:?} ({:.2} us/decision)",
        n,
        elapsed,
        elapsed.as_nanos() as f64 / 1000.0 / n as f64
    );
}

#[allow(dead_code)]
fn bench_restricted_allowed_decisions() {
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(action(), scope());
    let gateway = PermissionGateway::new(policy, revocation);
    let ctx = context();
    let n = 10_000;

    let start = Instant::now();
    for _ in 0..n {
        match gateway.decide(&action(), &scope(), &ctx) {
            Ok(_) => {}
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    let elapsed = start.elapsed();

    println!(
        "restricted_allowed: {} decisions in {:?} ({:.2} us/decision)",
        n,
        elapsed,
        elapsed.as_nanos() as f64 / 1000.0 / n as f64
    );
}

#[allow(dead_code)]
fn bench_revocation_check() {
    let revocation = Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(action(), scope());
    let gateway = PermissionGateway::new(policy, revocation.clone());
    let mut ctx = context();
    ctx.consent_receipt_id = Some(ReceiptId(1));
    let n = 10_000;

    let start = Instant::now();
    for _ in 0..n {
        match gateway.is_consent_revoked(&ReceiptId(1)) {
            Ok(_) => {}
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    let elapsed = start.elapsed();

    println!(
        "revocation_check: {} checks in {:?} ({:.2} us/check)",
        n,
        elapsed,
        elapsed.as_nanos() as f64 / 1000.0 / n as f64
    );
}

#[allow(dead_code)]
fn main() {
    bench_deny_all_decisions();
    bench_restricted_allowed_decisions();
    bench_revocation_check();
}
