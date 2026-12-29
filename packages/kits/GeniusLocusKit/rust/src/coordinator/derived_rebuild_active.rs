//! `EstateCoordinator::derived_rebuild_active`: True while any derived-state rebuild span is open
//! for `handle`.

use super::*;

impl EstateCoordinator {
    /// True while any derived-state rebuild span is open for `handle`.
    pub fn derived_rebuild_active(&self, handle: &EstateHandle) -> bool {
        self.derived_rebuild_depth.borrow().get(handle).copied().unwrap_or(0) > 0
    }
}
