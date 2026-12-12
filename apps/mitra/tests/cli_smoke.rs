//! CLI smoke tests: invoke the built `mitra` binary directly.

use std::process::Command;

fn mitra_bin() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("CARGO_BIN_EXE_mitra") {
        return std::path::PathBuf::from(path);
    }
    // Fallback for manual invocation outside of `cargo test`.
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/mitra.exe")
}

fn run(args: &[&str]) -> std::process::Output {
    match Command::new(mitra_bin()).args(args).output() {
        Ok(output) => output,
        Err(err) => panic!("mitra binary is runnable: {err}"),
    }
}

#[test]
fn version_smoke() {
    let output = run(&["version"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mitra "));
}

#[test]
fn foundation_status_smoke() {
    let output = run(&["foundation-status"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Phase 01 foundation"));
}

#[test]
fn config_smoke() {
    let output = run(&["config"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("max_concurrent_tasks"));
    assert!(stdout.contains("data_directory"));
}

#[test]
fn lifecycle_demo_smoke() {
    let output = run(&["lifecycle-demo"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("lifecycle demo"));
    assert!(stdout.contains("terminal protection"));
    assert!(stdout.contains("journal entries"));
}

#[test]
fn permission_demo_smoke() {
    let output = run(&["permission-demo"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("deny-by-default"));
    assert!(stdout.contains("scope mismatch denied"));
    assert!(stdout.contains("revoked consent denied"));
}

#[test]
fn cancel_demo_smoke() {
    let output = run(&["cancel-demo"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("cooperative cancellation safe and idempotent"));
}

#[test]
fn unknown_command_errors() {
    let output = run(&["bogus"]);
    assert!(!output.status.success());
}

#[test]
fn no_args_prints_usage() {
    let output = run(&[]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage: mitra <command>"));
}
