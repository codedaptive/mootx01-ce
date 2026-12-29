//! The production seams of `ManagerLaneKeepAlive`: a condition-variable wait, the system
//! clock and a named thread per loop.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::keep_alive_cancel::KeepAliveCancel;
use super::keep_alive_sleeper::KeepAliveSleeper;
use super::manager_lane_keep_alive::ManagerLaneKeepAlive;
use super::manager_lane_check::ManagerLaneCheck;

/// Waits on the loop's cancel signal with a timeout, so `stop` or a replacing `record_user_check`
/// wakes it at once.
struct CondvarSleeper;

impl KeepAliveSleeper for CondvarSleeper {
    fn sleep(&self, seconds: u64, cancel: &KeepAliveCancel) -> bool {
        cancel.wait(Duration::from_secs(seconds))
    }
}

impl ManagerLaneKeepAlive {
    /// The keep-alive moot-mgr runs, over `check` (the lane client's `check()`). Each loop runs on its own thread; a
    /// thread the OS refuses to start leaves the automatic check off until the next
    /// `record_user_check`, while the user's verbs keep working.
    pub(crate) fn production(check: Box<dyn Fn() -> ManagerLaneCheck + Send + Sync>) -> Arc<Self> {
        ManagerLaneKeepAlive::new(
            check,
            Box::new(CondvarSleeper),
            Box::new(SystemTime::now),
            Box::new(|job| {
                let _ = std::thread::Builder::new().name("moot-mgr.ManagerLaneKeepAlive".to_owned()).spawn(job);
            }),
        )
    }
}
