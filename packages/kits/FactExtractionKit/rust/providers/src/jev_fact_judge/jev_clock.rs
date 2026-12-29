use std::sync::Arc;

/// Milliseconds on the clock the pause is measured on: the host's wall
/// clock, a test's fixed one.
pub type JevClock = Arc<dyn Fn() -> i64 + Send + Sync>;
