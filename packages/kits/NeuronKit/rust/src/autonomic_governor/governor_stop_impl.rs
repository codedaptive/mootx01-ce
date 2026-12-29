// autonomic_governor/governor_stop_impl.rs
//
// Inherent impl of `GovernorStop`, with its private helper `STOP_POLL_SLICE`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::GovernorStop;

/// Longest single condvar wait inside `wait_timeout`.
///
/// Writes made directly to the shared `AtomicBool` (outside `stop()`) do not
/// notify the condvar. A sleeper re-checks the flag at least this often, so such
/// a write is seen within this bound. Bounds external-store latency, not
/// stop-via-`stop()` latency, which is immediate.
const STOP_POLL_SLICE: Duration = Duration::from_millis(50);

impl GovernorStop {
    /// Create an unstopped signal with its own flag.
    pub fn new() -> Self {
        Self::from_flag(Arc::new(AtomicBool::new(false)))
    }

    /// Adopt an existing shared flag as the stop state.
    ///
    /// Storing `true` on that flag directly also stops the loop. Sleepers see it
    /// within `STOP_POLL_SLICE`, not immediately, because no condvar notify occurs.
    pub fn from_flag(flag: Arc<AtomicBool>) -> Self {
        Self {
            flag,
            wakeup: Arc::new((Mutex::new(()), Condvar::new())),
        }
    }

    /// Latch the stop and wake every waiter. Idempotent and non-blocking: it
    /// takes the wake-up lock only briefly and never waits on the loop.
    pub fn stop(&self) {
        self.flag.store(true, Ordering::SeqCst);
        let (lock, condvar) = &*self.wakeup;
        let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        condvar.notify_all();
    }

    /// True once `stop()` has been called on any clone, or the flag was set directly.
    pub fn is_stopped(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    /// Sleep for up to `timeout`, returning early when stopped.
    ///
    /// Returns `true` if the signal is stopped when this returns (including when it
    /// was already stopped on entry), `false` if the full timeout elapsed unstopped.
    /// This is a sleep primitive, so it reads `Instant` for its own deadline; no
    /// engine decision depends on the value.
    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        // Real-time sleep deadline only; never used as an engine timestamp.
        let deadline = Instant::now() + timeout;
        let (lock, condvar) = &*self.wakeup;
        let mut guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if self.is_stopped() {
                return true;
            }
            // Real-time sleep progress only; never stored as an engine result.
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            let slice = (deadline - now).min(STOP_POLL_SLICE);
            guard = condvar
                .wait_timeout(guard, slice)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}
