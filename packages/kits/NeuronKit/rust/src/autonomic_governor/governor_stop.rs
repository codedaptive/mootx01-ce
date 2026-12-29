// autonomic_governor/governor_stop.rs
//
// The `GovernorStop` struct.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};

/// Shared stop signal for a governor loop.
///
/// Clones share one flag and one wake-up channel. `stop()` on any clone latches
/// the flag and wakes every thread sleeping in `wait_timeout`. The governor loop
/// sleeps through this type, so a stop takes effect without waiting out a base tick.
///
/// Used by:
/// - the governor's own run loop (between ticks, never mid-tick);
/// - a host that needs to stop a loop it does not own (`stop_signal()`);
/// - host worker threads that want an interruptible sleep between claims.
#[derive(Clone, Default)]
pub struct GovernorStop {
    /// Latched stop flag. Shared so `from_flag` can adopt a flag the caller
    /// already passes around (`with_stop_flag_tick_and_pool` takes a
    /// caller-supplied stop flag).
    pub(super) flag: Arc<AtomicBool>,
    /// Guards the wait/notify handshake. `stop()` takes this lock while it
    /// notifies, so a waiter that has just checked the flag cannot miss the wake-up.
    pub(super) wakeup: Arc<(Mutex<()>, Condvar)>,
}
