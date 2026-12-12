//! Benchmarks for the cancellation token.
//! Uses only std::time::Instant — no external benchmarking dependencies.

use mitra_core::cancellation::CancellationToken;
use std::sync::Arc;
use std::time::Instant;

#[allow(dead_code)]
fn bench_request_confirm_cycle() {
    let token = CancellationToken::new();
    let n = 100_000;

    let start = Instant::now();
    for _ in 0..n {
        token.request();
        token.confirm();
    }
    let elapsed = start.elapsed();

    println!(
        "request_confirm_cycle: {} cycles in {:?} ({:.2} ns/cycle)",
        n,
        elapsed,
        elapsed.as_nanos() as f64 / n as f64
    );
}

#[allow(dead_code)]
fn bench_concurrent_requests() {
    let token = Arc::new(CancellationToken::new());
    let n = 10_000;
    let thread_count = 8;

    let start = Instant::now();
    let mut handles = Vec::new();
    for _ in 0..thread_count {
        let t = token.clone();
        handles.push(std::thread::spawn(move || {
            for _ in 0..n {
                t.request();
            }
        }));
    }
    for handle in handles {
        let _ = handle.join();
    }
    let elapsed = start.elapsed();

    let total = n * thread_count;
    println!(
        "concurrent_requests: {} requests across {} threads in {:?} ({:.2} ns/request)",
        total,
        thread_count,
        elapsed,
        elapsed.as_nanos() as f64 / total as f64
    );
}

#[allow(dead_code)]
fn main() {
    bench_request_confirm_cycle();
    bench_concurrent_requests();
}
