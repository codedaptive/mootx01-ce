//! The manager-lane client's stop latch (Perkins F-A, Orc #30168): after a `finish` that
//! failed before the server signature checked, no automatic check sends a request until a
//! user verb has started after that failure.

use super::manager_lane_outcome::ManagerLaneOutcome;

/// Set by an action whose `finish` failed unverified. Kept under the lane mutex.
pub(super) struct StopLatch {
    /// `user_verbs_begun` when the latch was set: only a user verb whose ticket is greater
    /// began after the failure, and only such a verb clears the latch.
    pub(super) begun: u64,
    /// The failure an automatic check reports while the latch holds.
    pub(super) outcome: ManagerLaneOutcome,
}
