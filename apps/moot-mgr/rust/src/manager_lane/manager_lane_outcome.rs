//! The outcome of one manager-lane action (S-527).

use super::manager_lane_error::ManagerLaneError;

/// What `set_up`, `connect` or `status` ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerLaneOutcome {
    Connected,
    NeedsPassword,
    Failed(ManagerLaneError),
}
