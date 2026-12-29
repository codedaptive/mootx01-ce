//! The last manager-lane outcome moot-mgr knows, from its own automatic check or from the
//! user's latest lane verb, as `GET /api/lane` serves it.

use std::time::SystemTime;

use super::manager_lane_outcome::ManagerLaneOutcome;

/// The latest lane outcome and when it was taken. `outcome` and `checked_at` are None
/// until the first check or verb; `automatic` is false while the automatic check is
/// stopped (after `daemon_not_verified`) until the user asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerLaneKeepAliveStatus {
    pub outcome: Option<ManagerLaneOutcome>,
    pub checked_at: Option<SystemTime>,
    pub automatic: bool,
}
