//! `EstateCoordinator::is_frozen_handle`: Whether the handle is registered as frozen for this
//! coordinator.

use super::*;

impl EstateCoordinator {
    /// Whether the handle is registered as frozen for this coordinator.
    pub(crate) fn is_frozen_handle(&self, handle: &EstateHandle) -> bool {
        self.matrix_frozen_handles.contains(handle)
    }
}
