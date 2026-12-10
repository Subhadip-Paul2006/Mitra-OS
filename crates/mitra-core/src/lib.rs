//! Phase 01 foundation metadata. Runtime services begin in Phase 02.

/// The architectural phase implemented by this workspace.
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
