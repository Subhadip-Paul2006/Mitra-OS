//! Phase 01 foundation metadata plus Stage 1A prototype runtime services.
//!
//! Stage 1A implements a limited, independently testable Core foundation
//! (task lifecycle, permission policy, cancellation, configuration, errors,
//! logging) without authorizing the full Phase 02 runtime. `PHASE` remains 1
//! because no Phase 02 runtime service is activated by this workspace.

pub mod cancellation;
pub mod config;
pub mod error;
pub mod execution;
pub mod lifecycle;
pub mod logging;
pub mod permission;
pub mod persistence;
pub mod recovery;

pub use error::{MitraError, MitraResult};

pub const PHASE: u8 = 1;

/// Human-readable foundation status; does not imply runtime readiness.
#[must_use]
pub const fn foundation_status() -> &'static str {
    "Phase 01 foundation; runtime subsystems are not implemented"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_identifies_the_foundation() {
        assert_eq!(PHASE, 1);
        assert!(foundation_status().contains("not implemented"));
    }
}
