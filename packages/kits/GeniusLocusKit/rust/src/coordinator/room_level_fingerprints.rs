//! `EstateCoordinator::room_level_fingerprints`: Every room-level container fingerprint (room
//! non-empty) with its bitwise-OR aggregate over the container's active drawers.

use super::*;

impl EstateCoordinator {
    // MARK: - room_level_fingerprints

    /// Every room-level container fingerprint (room non-empty) with its
    /// bitwise-OR aggregate over the container's active drawers.
    ///
    /// The maintenance daemon's fingerprint-drift signal reads these as the
    /// live per-scope fingerprint and compares them against a prior snapshot.
    /// Delegates to `Estate::room_level_fingerprints`, which reads the OR
    /// aggregates the recall pruner maintains straight from the
    /// `container_fingerprints` table — no drawer scan (B-1 compliance).
    pub fn room_level_fingerprints(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<locus_kit::container_fingerprint_store::RoomLevelEntry>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .room_level_fingerprints()
            .map_err(|e| remap("roomLevelFingerprints", "", e).into())
    }
}
