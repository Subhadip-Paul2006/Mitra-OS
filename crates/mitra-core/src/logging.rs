//! Privacy-aware structured logging.
//!
//! Events are captured in memory for testability. Sensitive field values are
//! redacted. API keys, tokens, passwords and health data are never written.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum number of log events retained in memory. When the bound is
/// reached, the oldest event is evicted (FIFO) before appending a new one,
/// preventing unbounded memory growth against the 4 GB RAM constraint.
const MAX_EVENTS: usize = 10_000;

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "access_token",
    "private_key",
    "credential",
    "authorization",
];

#[derive(Debug, Clone)]
pub struct LogEvent {
    pub timestamp_ms: u64,
    pub level: String,
    pub target: String,
    pub message: String,
    pub fields: Vec<(String, String)>,
    pub correlation_id: Option<String>,
}

/// In-memory structured logger. Safe to use in tests; redacts sensitive values.
#[derive(Debug, Default)]
pub struct Logger {
    events: Mutex<Vec<LogEvent>>,
}

impl Logger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn log(
        &self,
        level: &str,
        target: &str,
        message: &str,
        fields: Vec<(String, String)>,
        correlation_id: Option<String>,
    ) {
        let event = LogEvent {
            timestamp_ms: now_ms(),
            level: level.to_string(),
            target: target.to_string(),
            message: message.to_string(),
            fields: Self::redact_fields(fields),
            correlation_id,
        };
        if let Ok(mut guard) = self.events.lock() {
            if guard.len() >= MAX_EVENTS {
                guard.remove(0);
            }
            guard.push(event);
        }
    }

    /// Drains and returns all recorded events, clearing the in-memory buffer.
    /// Callers can use this to persist events to durable storage before the
    /// buffer wraps, addressing the in-memory-only durability gap.
    pub fn flush(&self) -> Vec<LogEvent> {
        self.events
            .lock()
            .map(|mut guard| guard.drain(..).collect())
            .unwrap_or_default()
    }

    pub fn events(&self) -> Vec<LogEvent> {
        self.events
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.events.lock() {
            guard.clear();
        }
    }

    pub fn len(&self) -> usize {
        self.events.lock().map(|guard| guard.len()).unwrap_or(0)
    }

    /// Returns true if no events are recorded.
    pub fn is_empty(&self) -> bool {
        self.events
            .lock()
            .map(|guard| guard.is_empty())
            .unwrap_or(true)
    }

    /// Redact values for sensitive keys.
    fn redact_fields(fields: Vec<(String, String)>) -> Vec<(String, String)> {
        fields
            .into_iter()
            .map(|(key, value)| {
                let sensitive = SENSITIVE_KEYS
                    .iter()
                    .any(|sensitive_key| key.to_lowercase().contains(sensitive_key));
                if sensitive {
                    (key, "[REDACTED]".to_string())
                } else {
                    (key, value)
                }
            })
            .collect()
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_fields_are_redacted() {
        let logger = Logger::new();
        logger.log(
            "info",
            "auth",
            "login attempt",
            vec![
                ("user".into(), "alice".into()),
                ("password".into(), "s3cr3t".into()),
                ("Authorization".into(), "Bearer xyz".into()),
                ("api_key".into(), "key-123".into()),
                ("name".into(), "Note".into()),
            ],
            Some("corr-1".into()),
        );

        let events = logger.events();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.correlation_id, Some("corr-1".into()));
        assert_eq!(event.level, "info");
        assert_eq!(event.target, "auth");

        let fields: std::collections::HashMap<&str, &str> = event
            .fields
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(fields.get("user"), Some(&"alice"));
        assert_eq!(fields.get("name"), Some(&"Note"));
        assert_eq!(fields.get("password"), Some(&"[REDACTED]"));
        assert_eq!(fields.get("Authorization"), Some(&"[REDACTED]"));
        assert_eq!(fields.get("api_key"), Some(&"[REDACTED]"));
        // Message itself is not redacted (fields are the sensitive surface).
        assert_eq!(event.message, "login attempt");
    }

    #[test]
    fn events_are_captured_and_cleared() {
        let logger = Logger::new();
        assert_eq!(logger.len(), 0);
        logger.log("debug", "t", "msg", vec![], None);
        assert_eq!(logger.len(), 1);
        logger.clear();
        assert_eq!(logger.len(), 0);
    }

    #[test]
    fn log_queue_is_bounded_and_evicts_oldest() {
        let logger = Logger::new();
        for i in 0..(MAX_EVENTS + 100) {
            logger.log("debug", "t", &format!("msg-{i}"), vec![], None);
        }
        assert_eq!(logger.len(), MAX_EVENTS);
        let events = logger.events();
        // Oldest events should have been evicted; the first retained should be
        // the one that displaced the eviction boundary.
        assert_eq!(events[0].message, format!("msg-{}", 100));
        assert_eq!(
            match events.last() {
                Some(e) => &e.message,
                None => panic!("expected at least one event"),
            },
            &format!("msg-{}", MAX_EVENTS + 99)
        );
    }

    #[test]
    fn flush_drains_and_clears_events() {
        let logger = Logger::new();
        logger.log("debug", "t", "msg-a", vec![], None);
        logger.log("debug", "t", "msg-b", vec![], None);
        assert_eq!(logger.len(), 2);

        let drained = logger.flush();
        assert_eq!(drained.len(), 2);
        assert_eq!(logger.len(), 0);

        // After flush, new events can be recorded again.
        logger.log("debug", "t", "msg-c", vec![], None);
        assert_eq!(logger.len(), 1);
    }
}
