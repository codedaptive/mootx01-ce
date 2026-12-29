//! `EstateCoordinator::estate_for`: Resolve a handle to its live estate; returns `EstateNotOpen`
//! for a stale or never-issued handle.

use super::*;

impl EstateCoordinator {
    /// Resolve a handle to its live estate; returns `EstateNotOpen` for a stale
    /// or never-issued handle.
    pub fn estate_for(&self, handle: &EstateHandle) -> Result<&Estate, GeniusLocusKitError> {
        self.registry
            .get(handle)
            .ok_or(GeniusLocusKitError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            })
    }
}
