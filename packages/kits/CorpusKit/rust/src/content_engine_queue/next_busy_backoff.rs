// next_busy_backoff.rs: `next_busy_backoff`, the doubling busy-store pause.

use super::*;

/// The pause after a busy pass, given the pause used after the previous
/// consecutive busy pass (`None` for the first). Doubles up to
/// `CONTENT_DRAIN_BUSY_BACKOFF_MAX`; the worker resets to `None` on any pass
/// that meets no busy store.
pub(crate) fn next_busy_backoff(previous: Option<Duration>) -> Duration {
    match previous {
        None => CONTENT_DRAIN_BUSY_BACKOFF_INITIAL,
        Some(pause) => (pause * 2).min(CONTENT_DRAIN_BUSY_BACKOFF_MAX),
    }
}
