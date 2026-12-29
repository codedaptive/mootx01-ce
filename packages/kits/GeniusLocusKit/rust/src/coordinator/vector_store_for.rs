//! `EstateCoordinator::vector_store_for`: Return a clone of the `VectorStore` registered for
//! `handle`, or `None` when no store has been registered.

use super::*;

impl EstateCoordinator {
    /// Return a clone of the `VectorStore` registered for `handle`, or `None`
    /// when no store has been registered.
    ///
    /// Two consumers:
    ///   - the expunge orchestration path invalidates the standalone store's
    ///     resident slot after `Corpus::remove` deletes from the shared backing
    ///     table (in-crate);
    ///   - the AriaMcpKit autonomic governor reads the live store to build the
    ///     default standing-signal specs at registration time (cross-crate);
    ///     that caller is why this accessor is `pub`.
    pub fn vector_store_for(&self, handle: &EstateHandle) -> Option<Arc<VectorStore>> {
        self.vector_stores.get(handle).map(Arc::clone)
    }
}
