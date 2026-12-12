use std::process::ExitCode;

use mitra_core::{
    cancellation::{CancellationState, CancellationToken},
    config::AppConfig,
    lifecycle::*,
    permission::*,
};

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("version" | "--version" | "-V") => cmd_version(),
        Some("foundation-status") => cmd_foundation_status(),
        Some("config") => cmd_config(),
        Some("lifecycle-demo") => cmd_lifecycle_demo(),
        Some("permission-demo") => cmd_permission_demo(),
        Some("cancel-demo") => cmd_cancel_demo(),
        Some("help" | "--help" | "-h") => cmd_help(),
        Some(other) => {
            eprintln!("error: unknown command '{other}'");
            usage();
            ExitCode::from(2)
        }
        None => {
            usage();
            ExitCode::from(2)
        }
    }
}

fn cmd_version() -> ExitCode {
    println!("mitra {}", env!("CARGO_PKG_VERSION"));
    ExitCode::SUCCESS
}

fn cmd_foundation_status() -> ExitCode {
    println!("{}", mitra_core::foundation_status());
    ExitCode::SUCCESS
}

fn cmd_config() -> ExitCode {
    match AppConfig::validated() {
        Ok(config) => {
            println!("config (validated defaults):");
            println!("  max_concurrent_tasks = {}", config.max_concurrent_tasks);
            println!(
                "  default_task_timeout_ms = {}",
                config.default_task_timeout_ms
            );
            println!("  data_directory = {}", config.data_directory);
            println!("  log_level = {}", config.log_level);
            println!("  enable_audit_log = {}", config.enable_audit_log);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

fn cmd_lifecycle_demo() -> ExitCode {
    let clock = FakeClock::new(1000);
    let mut task = Task::new(TaskId(1), &clock);
    println!(
        "lifecycle demo: task {:?} created in {:?}",
        task.id, task.state
    );

    let steps = [
        (TaskState::Validating, "admission review started"),
        (TaskState::Queued, "validated and queued"),
        (TaskState::Running, "attempt lease acquired"),
        (TaskState::Succeeded, "result committed"),
    ];
    for (to, reason) in steps {
        match task.transition(to, reason, &clock) {
            Ok(record) => {
                let from = record.from.unwrap_or(TaskState::Created);
                println!(
                    "  {:?} -> {:?} (version={}, generation={})",
                    from, record.to, record.version.0, record.generation.0
                );
            }
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::from(1);
            }
        }
    }

    // Terminal-state protection: transitioning out of Succeeded must fail.
    match task.transition(TaskState::Running, "should fail", &clock) {
        Err(err) => println!("  terminal protection: {err}"),
        Ok(_) => {
            eprintln!("error: terminal transition was not rejected");
            return ExitCode::from(1);
        }
    }

    println!("journal entries: {}", task.journal.len());
    ExitCode::SUCCESS
}

fn cmd_permission_demo() -> ExitCode {
    // Deny-by-default: every request is denied even with a valid context.
    let revocation = std::sync::Arc::new(RevocationStore::new());
    let gateway = PermissionGateway::new(DenyAllPolicy, revocation);

    let ctx = PermissionContext {
        actor: "alice".into(),
        capability: "write".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: None,
    };
    let action = ActionId("file:write".into());
    let scope = ResourceScope("file:/tmp/note.txt".into());

    match gateway.decide(&action, &scope, &ctx) {
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
        Ok(decision) => match decision {
            Decision::Denied { receipt, denial } => {
                println!("permission demo: deny-by-default -> {}", denial.reason);
                println!(
                    "  receipt {} action={} actor={} outcome=denied",
                    receipt.id.0, receipt.action.0, receipt.actor
                );
            }
            Decision::Allowed { .. } | Decision::ApprovalRequired { .. } => {
                eprintln!("error: expected denial but got approval");
                return ExitCode::from(1);
            }
        },
    }

    // Allow-list policy: registered action/scope permitted, everything else denied.
    let revocation2 = std::sync::Arc::new(RevocationStore::new());
    let policy = RestrictedPolicy::new();
    policy.permit(
        ActionId("file:read".into()),
        ResourceScope("file:/tmp/note.txt".into()),
    );
    let gateway2 = PermissionGateway::new(policy, revocation2.clone());

    let ctx2 = PermissionContext {
        actor: "bob".into(),
        capability: "read".into(),
        target: "file:/tmp/note.txt".into(),
        expiry_ms: None,
        consent_receipt_id: Some(ReceiptId(7)),
    };
    match gateway2.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &ctx2,
    ) {
        Ok(Decision::Allowed { receipt }) => {
            println!(
                "permission demo: allow-list permits file:read (receipt {})",
                receipt.id.0
            );
        }
        Ok(_) => {
            eprintln!("error: expected allow");
            return ExitCode::from(1);
        }
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    }

    // Scope mismatch is denied.
    match gateway2.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/other.txt".into()),
        &ctx2,
    ) {
        Ok(Decision::Denied { .. }) => println!("permission demo: scope mismatch denied"),
        Ok(_) => {
            eprintln!("error: expected denial for scope mismatch");
            return ExitCode::from(1);
        }
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    }

    // Revoked consent is denied.
    match revocation2.revoke(&ReceiptId(7)) {
        Ok(()) => {}
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    }
    match gateway2.decide(
        &ActionId("file:read".into()),
        &ResourceScope("file:/tmp/note.txt".into()),
        &ctx2,
    ) {
        Ok(Decision::Denied { .. }) => println!("permission demo: revoked consent denied"),
        Ok(_) => {
            eprintln!("error: expected denial after revocation");
            return ExitCode::from(1);
        }
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    }

    ExitCode::SUCCESS
}

fn cmd_cancel_demo() -> ExitCode {
    let token = CancellationToken::new();
    if token.state() != CancellationState::Idle || token.is_cancelled() || token.is_confirmed() {
        eprintln!("error: token did not start idle");
        return ExitCode::from(1);
    }

    // First request succeeds; repeat is idempotent; request is not confirmation.
    if !token.request() || token.request() || token.is_confirmed() {
        eprintln!("error: cancellation request handling failed");
        return ExitCode::from(1);
    }
    if token.state() != CancellationState::Requested || !token.is_cancelled() {
        eprintln!("error: token should be requested, not confirmed");
        return ExitCode::from(1);
    }

    // Confirm separately; idempotent; no resurrection.
    if !token.confirm() || token.confirm() || token.request() {
        eprintln!("error: cancellation confirmation handling failed");
        return ExitCode::from(1);
    }
    if token.state() != CancellationState::Confirmed || !token.is_confirmed() {
        eprintln!("error: token should be confirmed");
        return ExitCode::from(1);
    }

    println!("cancel demo: cooperative cancellation safe and idempotent");
    ExitCode::SUCCESS
}

fn cmd_help() -> ExitCode {
    usage();
    ExitCode::SUCCESS
}

fn usage() {
    eprintln!("Usage: mitra <command>");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  version            Show version");
    eprintln!("  foundation-status  Show foundation status");
    eprintln!("  config             Show validated local configuration");
    eprintln!("  lifecycle-demo     Demonstrate the synthetic task lifecycle");
    eprintln!("  permission-demo    Demonstrate fail-closed permission decisions");
    eprintln!("  cancel-demo        Demonstrate safe cooperative cancellation");
    eprintln!("  help               Show this help");
}
