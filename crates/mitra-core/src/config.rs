//! Small, validated local configuration contract.
//!
//! No embedded secrets, no mandatory cloud dependency, explicit defaults.

use crate::error::{MitraError, MitraResult};

const LOG_LEVELS: &[&str] = &["error", "warn", "info", "debug", "trace"];

/// Application configuration with explicit defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub max_concurrent_tasks: u32,
    pub default_task_timeout_ms: u64,
    pub data_directory: String,
    pub log_level: String,
    pub enable_audit_log: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            max_concurrent_tasks: 4,
            default_task_timeout_ms: 30_000,
            data_directory: ".mitra/data".into(),
            log_level: "info".into(),
            enable_audit_log: true,
        }
    }
}

impl AppConfig {
    /// Build config with validated defaults.
    pub fn validated() -> MitraResult<Self> {
        let config = Self::default();
        config.validate()?;
        Ok(config)
    }

    /// Validate every field; reject invalid values.
    pub fn validate(&self) -> MitraResult<()> {
        if self.max_concurrent_tasks == 0 {
            return Err(MitraError::Config {
                key: "max_concurrent_tasks".into(),
                reason: "must be greater than 0".into(),
            });
        }
        if self.max_concurrent_tasks > 1024 {
            return Err(MitraError::Config {
                key: "max_concurrent_tasks".into(),
                reason: "must not exceed 1024 on the 4 GB target".into(),
            });
        }
        if self.default_task_timeout_ms == 0 {
            return Err(MitraError::Config {
                key: "default_task_timeout_ms".into(),
                reason: "must be greater than 0".into(),
            });
        }
        if self.data_directory.is_empty() {
            return Err(MitraError::Config {
                key: "data_directory".into(),
                reason: "must not be empty".into(),
            });
        }
        if !LOG_LEVELS.contains(&self.log_level.as_str()) {
            return Err(MitraError::Config {
                key: "log_level".into(),
                reason: format!("must be one of {}", LOG_LEVELS.join(", ")),
            });
        }
        Ok(())
    }

    /// Return a copy with an override applied and re-validated.
    pub fn with_max_concurrent_tasks(mut self, value: u32) -> MitraResult<Self> {
        self.max_concurrent_tasks = value;
        self.validate()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(AppConfig::validated().is_ok());
    }

    #[test]
    fn max_concurrent_tasks_zero_rejected() {
        assert!(AppConfig::default().with_max_concurrent_tasks(0).is_err());
    }

    #[test]
    fn max_concurrent_tasks_too_high_rejected() {
        assert!(
            AppConfig::default()
                .with_max_concurrent_tasks(1025)
                .is_err()
        );
    }

    #[test]
    fn max_concurrent_tasks_boundary_accepted() {
        assert!(AppConfig::default().with_max_concurrent_tasks(1).is_ok());
        assert!(AppConfig::default().with_max_concurrent_tasks(1024).is_ok());
    }

    #[test]
    fn timeout_zero_rejected() {
        let config = AppConfig {
            default_task_timeout_ms: 0,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn empty_data_directory_rejected() {
        let config = AppConfig {
            data_directory: "".into(),
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn invalid_log_level_rejected() {
        let config = AppConfig {
            log_level: "verbose".into(),
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }
}
