//! `EstateCoordinator::graph_cache`: The `GraphCache` registered for `handle`, if any.

use super::*;

impl EstateCoordinator {
    /// The `GraphCache` registered for `handle`, if any. The `matrixAware` recall
    /// path reads this to populate the `graph` score column.
    pub fn graph_cache(&self, handle: &EstateHandle) -> Option<&Arc<dyn crate::recall::GraphCache>> {
        self.graph_caches.get(handle)
    }
}
