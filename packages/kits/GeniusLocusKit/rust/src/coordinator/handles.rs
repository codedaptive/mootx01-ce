//! `EstateCoordinator::handles`: Snapshot of currently-open estate handles.

use super::*;

impl EstateCoordinator {
    /// Snapshot of currently-open estate handles. `HashMap`-iteration order
    /// (unspecified); callers needing stable order sort by `estate_uuid`.
    pub fn handles(&self) -> Vec<EstateHandle> {
        self.registry.keys().copied().collect()
    }
}
