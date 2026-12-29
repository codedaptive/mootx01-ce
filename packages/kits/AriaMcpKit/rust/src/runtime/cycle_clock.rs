use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The time source and the sleep the fact-extraction cycle runs on.
///
/// The settle loop reads the time at the start of each pass and again when it
/// measures a retry wait after a pass, and sleeps through held leases and scheduled retries. Both go
/// through this seam so the loop can be driven by a clock that a caller
/// advances, without real time passing. Production passes [`CycleClock::wall`].
#[derive(Clone)]
pub(crate) struct CycleClock {
    /// The current instant, in milliseconds since the Unix epoch.
    pub(crate) now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    /// Blocks the calling thread for the given span.
    pub(crate) sleep: Arc<dyn Fn(Duration) + Send + Sync>,
}

impl CycleClock {
    /// The system wall clock and `std::thread::sleep`. A clock set before the
    /// epoch reads as 0.
    pub(crate) fn wall() -> Self {
        Self {
            now_ms: Arc::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64
            }),
            sleep: Arc::new(std::thread::sleep),
        }
    }
}
