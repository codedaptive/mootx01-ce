// content_drain_busy_backoff_initial.rs: `CONTENT_DRAIN_BUSY_BACKOFF_INITIAL`, the
// first busy-store pause.

use super::*;

/// First pause after a drain pass met a busy store. 50 ms is long enough for
/// a writer's current statement to finish (SQLite's own busy handler has
/// already waited `busy_timeout_secs` inside the pass, so this pause is on top
/// of that wait) and short enough that a one-off collision costs almost
/// nothing.
pub const CONTENT_DRAIN_BUSY_BACKOFF_INITIAL: Duration = Duration::from_millis(50);
