//! `EstateCoordinator::assign_derived_rebuild_generation`: Assign `handle` a fresh span generation.

use super::*;

impl EstateCoordinator {
    /// Assign `handle` a fresh span generation. Called when the estate is
    /// registered (`open_with_policy`, `register_estate`), so a generation
    /// from before the open never matches a token the new open issues.
    pub(super) fn assign_derived_rebuild_generation(&self, handle: &EstateHandle) {
        let next = self.derived_rebuild_generation_serial.get().wrapping_add(1);
        self.derived_rebuild_generation_serial.set(next);
        self.derived_rebuild_generations.borrow_mut().insert(*handle, next);
    }
}
