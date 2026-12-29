//! `EstateCoordinator::chest_mates_lane_on`: Whether the contradiction hunt's chest-mates lane runs
//! for `handle`: the `chest_contradiction_candidates` preference reads `on` (default off; a stale
//! handle or unreadable row is off).

use super::*;

impl EstateCoordinator {
    /// Whether the contradiction hunt's chest-mates lane runs for `handle`:
    /// the `chest_contradiction_candidates` preference reads `on` (default
    /// off; a stale handle or unreadable row is off).
    pub(super) fn chest_mates_lane_on(&self, handle: &EstateHandle) -> bool {
        matches!(
            self.provisioned_preference(handle, crate::estate_preference::EstatePreferenceKey::ChestContradictionCandidates),
            Ok(crate::estate_preference::EstatePreferenceValue::On)
        )
    }
}
