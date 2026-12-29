//! `EstateCoordinator::register_vector_store`: Wire a `VectorStore` into the scored-recall vector
//! lane for `handle`.

use super::*;

impl EstateCoordinator {
    /// Wire a `VectorStore` into the scored-recall vector lane for `handle`.
    ///
    /// Activates the vector recall lane in `recall_scored` for Hybrid,
    /// CorpusOnly, and UnionBest modes. Replaces any store already registered
    /// for this handle (idempotent).
    pub fn register_vector_store(&mut self, handle: &EstateHandle, store: Arc<VectorStore>) {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.vector_stores.insert(*handle, store);
    }
}
