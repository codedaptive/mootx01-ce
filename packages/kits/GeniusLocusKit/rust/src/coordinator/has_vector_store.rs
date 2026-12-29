//! `EstateCoordinator::has_vector_store`: Returns `true` if a `VectorStore` is registered for
//! `handle`.

use super::*;

impl EstateCoordinator {
    /// Returns `true` if a `VectorStore` is registered for `handle`.
    ///
    /// Used by tests and the admin plane to verify that `provision` (or
    /// `register_vector_store`) wired the vector lane for the addressed estate.
    pub fn has_vector_store(&self, handle: &EstateHandle) -> bool {
        self.vector_stores.contains_key(handle)
    }
}
