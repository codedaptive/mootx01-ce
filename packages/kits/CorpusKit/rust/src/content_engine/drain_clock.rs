// drain_clock.rs: the drain clock type of the content engine and the corpus
// (`DrainClock`) and `epoch_millis`, which turns its reading into epoch
// milliseconds (S-521).

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// The drain's clock, read once per drain unit for the on-encoded encode-end
/// instant and for nothing else. Engines default it to the system clock at
/// construction; `with_drain_clock` injects a fixed one (S-521).
pub type DrainClock = Arc<dyn Fn() -> SystemTime + Send + Sync>;

/// Epoch milliseconds of `instant`; an instant before the epoch gives negative
/// milliseconds rather than failing.
pub(crate) fn epoch_millis(instant: SystemTime) -> i64 {
    match instant.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_millis() as i64,
        Err(e) => -(e.duration().as_millis() as i64),
    }
}

#[cfg(test)]
#[path = "drain_clock_tests.rs"]
mod tests;
