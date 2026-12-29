use super::JevClock;
use std::sync::Arc;

/// The wall clock in milliseconds since the Unix epoch.
pub fn jev_wall_clock() -> JevClock {
    Arc::new(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
            .min(i64::MAX as u128) as i64
    })
}
