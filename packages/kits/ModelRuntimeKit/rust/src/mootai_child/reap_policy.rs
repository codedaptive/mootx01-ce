#[cfg(test)]
use std::sync::Arc;
use std::time::Duration;

/// What one stop needs from the child's seams (its period, and in tests the
/// reap hold and reap error), taken when the stop begins. A stop thread
/// carries it so it never reads the state to learn them, and a fallback stop
/// (`FallbackStop`) keeps its own copy so its polls follow the same rules.
#[derive(Clone)]
pub(super) struct ReapPolicy {
    /// The length of the graceful exit period (counted from the stop request)
    /// and of the reap deadline (counted from the kill), which S-196 sets
    /// equal: `GRACEFUL_EXIT` in production.
    pub(super) period: Duration,
    /// Test seam (`State.reap_hold`): while it returns true a poll of the kill
    /// phase (the poll that precedes the SIGKILL and every one after it)
    /// reads "still running" without asking the OS.
    #[cfg(test)]
    pub(super) hold: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// Test seam (`State.reap_error`): while it returns an errno, every poll
    /// of the stop, before the SIGKILL and after it, fails with that error.
    #[cfg(test)]
    pub(super) error: Option<Arc<dyn Fn() -> Option<i32> + Send + Sync>>,
    /// Test seam (`State.signals_sent`): counts every SIGKILL sent.
    #[cfg(test)]
    pub(super) signals: Arc<std::sync::atomic::AtomicUsize>,
}
