//! Safe cooperative cancellation for local test tasks.
//!
//! A cancellation *request* is not the same as confirmed cancellation.
//! Cancellation is idempotent, terminal states cannot be cancelled, and a
//! cancelled task is never resurrected.

use std::sync::atomic::{AtomicU8, Ordering};

/// Cooperative cancellation token.
#[derive(Debug, Default)]
pub struct CancellationToken {
    state: AtomicU8,
}

const IDLE: u8 = 0;
const REQUESTED: u8 = 1;
const CONFIRMED: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancellationState {
    Idle,
    Requested,
    Confirmed,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> CancellationState {
        match self.state.load(Ordering::Acquire) {
            CONFIRMED => CancellationState::Confirmed,
            REQUESTED => CancellationState::Requested,
            _ => CancellationState::Idle,
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.state() != CancellationState::Idle
    }

    pub fn is_confirmed(&self) -> bool {
        self.state() == CancellationState::Confirmed
    }

    /// Request cancellation. Idempotent: returns `true` only on the first
    /// request; subsequent requests return `false`. Once confirmed, requests
    /// are rejected (no resurrection).
    pub fn request(&self) -> bool {
        loop {
            let current = self.state.load(Ordering::Acquire);
            if current == CONFIRMED {
                return false;
            }
            if current == REQUESTED {
                return false;
            }
            match self.state.compare_exchange_weak(
                IDLE,
                REQUESTED,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(_observed) => continue,
            }
        }
    }

    /// Confirm the cancellation (e.g. after workers have acknowledged stop).
    /// Transitions `Requested` -> `Confirmed`. Idempotent.
    pub fn confirm(&self) -> bool {
        loop {
            let current = self.state.load(Ordering::Acquire);
            if current == CONFIRMED {
                return false;
            }
            if current != REQUESTED {
                return false;
            }
            match self.state.compare_exchange_weak(
                REQUESTED,
                CONFIRMED,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(_observed) => continue,
            }
        }
    }
}

/// Outcome of a synthetic worker run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerOutcome {
    /// The worker completed its work without being cancelled.
    Completed { steps_completed: u64 },
    /// The worker stopped because cancellation was confirmed.
    Cancelled { steps_completed: u64 },
}

/// Synthetic cooperative worker.
///
/// Runs `step` repeatedly and checks the cancellation token on every
/// iteration. The worker stops only when cancellation is confirmed -- a mere
/// request is advisory and does not stop the worker. `step` receives the
/// current step count and returns `true` to continue or `false` to finish.
/// The closure performs the work, so the worker itself does no real command
/// execution, filesystem access, or network access.
#[derive(Debug, Default, Clone, Copy)]
pub struct SyntheticWorker;

impl SyntheticWorker {
    pub fn new() -> Self {
        Self
    }

    /// Run `step` cooperatively until it returns `false` or cancellation is
    /// confirmed.
    pub fn run<F>(&self, token: &CancellationToken, mut step: F) -> WorkerOutcome
    where
        F: FnMut(u64) -> bool,
    {
        let mut steps_completed = 0;
        loop {
            if token.is_confirmed() {
                return WorkerOutcome::Cancelled { steps_completed };
            }
            if !step(steps_completed) {
                return WorkerOutcome::Completed { steps_completed };
            }
            steps_completed = steps_completed.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_is_idempotent_and_not_confirmation() {
        let token = CancellationToken::new();
        assert_eq!(token.state(), CancellationState::Idle);
        assert!(!token.is_cancelled());
        assert!(!token.is_confirmed());

        assert!(token.request());
        assert_eq!(token.state(), CancellationState::Requested);
        assert!(token.is_cancelled());
        assert!(!token.is_confirmed());

        // Repeated request is idempotent.
        assert!(!token.request());
        assert_eq!(token.state(), CancellationState::Requested);
    }

    #[test]
    fn confirmation_is_separate_and_idempotent() {
        let token = CancellationToken::new();
        // Cannot confirm before requesting.
        assert!(!token.confirm());
        assert_eq!(token.state(), CancellationState::Idle);

        assert!(token.request());
        assert_eq!(token.state(), CancellationState::Requested);
        assert!(token.confirm());
        assert_eq!(token.state(), CancellationState::Confirmed);
        assert!(token.is_confirmed());

        // Repeated confirm is idempotent.
        assert!(!token.confirm());
    }

    #[test]
    fn no_resurrection_after_confirmation() {
        let token = CancellationToken::new();
        token.request();
        token.confirm();
        assert_eq!(token.state(), CancellationState::Confirmed);

        assert!(!token.request());
        assert_eq!(token.state(), CancellationState::Confirmed);
    }

    #[test]
    fn concurrent_requests_converge() {
        let token = std::sync::Arc::new(CancellationToken::new());
        let mut handles = Vec::new();
        for _ in 0..8 {
            let t = token.clone();
            handles.push(std::thread::spawn(move || t.request()));
        }
        for handle in handles {
            match handle.join() {
                Ok(_) => {}
                Err(panic_info) => panic!("thread panicked: {:?}", panic_info),
            }
        }
        assert_eq!(token.state(), CancellationState::Requested);
        assert!(token.is_cancelled());
        assert!(!token.is_confirmed());
    }

    #[test]
    fn concurrent_request_and_confirm_converge() {
        let token = std::sync::Arc::new(CancellationToken::new());
        let mut handles = Vec::new();
        for _ in 0..4 {
            let t = token.clone();
            handles.push(std::thread::spawn(move || t.request()));
        }
        for _ in 0..4 {
            let t = token.clone();
            handles.push(std::thread::spawn(move || t.confirm()));
        }
        for handle in handles {
            match handle.join() {
                Ok(_) => {}
                Err(panic_info) => panic!("thread panicked: {:?}", panic_info),
            }
        }
        assert_eq!(token.state(), CancellationState::Confirmed);
        assert!(token.is_confirmed());
    }

    #[test]
    fn worker_completes_without_cancellation() {
        let token = CancellationToken::new();
        let worker = SyntheticWorker::new();
        let mut last_step = 0u64;

        let outcome = worker.run(&token, |step| {
            if step < 3 {
                last_step = step;
                true
            } else {
                false
            }
        });

        assert_eq!(outcome, WorkerOutcome::Completed { steps_completed: 3 });
        assert_eq!(last_step, 2);
    }

    #[test]
    fn requested_but_not_confirmed_does_not_stop_worker() {
        let token = CancellationToken::new();
        token.request();
        assert!(token.is_cancelled());
        assert!(!token.is_confirmed());

        let worker = SyntheticWorker::new();
        let outcome = worker.run(&token, |step| step < 2);

        assert_eq!(outcome, WorkerOutcome::Completed { steps_completed: 2 });
    }

    #[test]
    fn confirmed_cancellation_stops_worker() {
        let token = CancellationToken::new();
        let worker = SyntheticWorker::new();

        let outcome = worker.run(&token, |step| {
            if step == 2 {
                token.request();
                token.confirm();
            }
            true
        });

        assert_eq!(outcome, WorkerOutcome::Cancelled { steps_completed: 3 });
    }

    #[test]
    fn already_confirmed_token_stops_worker_immediately() {
        let token = CancellationToken::new();
        token.request();
        token.confirm();

        let worker = SyntheticWorker::new();
        let mut ran = false;

        let outcome = worker.run(&token, |_step| {
            ran = true;
            true
        });

        assert_eq!(outcome, WorkerOutcome::Cancelled { steps_completed: 0 });
        assert!(!ran, "confirmed token must not run the operation");
    }
}
