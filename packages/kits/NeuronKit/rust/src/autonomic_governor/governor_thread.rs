// autonomic_governor/governor_thread.rs
//
// The `GovernorThread` struct.

use std::thread::JoinHandle;

use super::GovernorStop;

/// Handle to a governor loop running on its own thread.
///
/// Returned by `AutonomicGovernor::spawn` and `spawn_with_before_tick`. Call
/// `stop_and_join()` to end the loop and wait until its thread has exited.
/// Dropping the handle signals stop but does not join, so the thread may still be
/// running briefly after the drop.
pub struct GovernorThread {
    /// Stop signal shared with the loop running on `handle`.
    pub(super) stop: GovernorStop,
    /// The loop's thread. `None` once `join` has taken it.
    pub(super) handle: Option<JoinHandle<()>>,
    /// Result of the first `join`, returned unchanged by later joins.
    pub(super) outcome: Option<Result<(), String>>,
}
