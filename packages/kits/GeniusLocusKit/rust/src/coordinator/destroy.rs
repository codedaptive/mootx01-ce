//! `EstateCoordinator::destroy`: Tear down an estate's derived sub-stores, then close it.

use super::*;

impl EstateCoordinator {
    /// Tear down an estate's derived sub-stores, then close it.
    ///
    /// Teardown sequence:
    ///   1. Calls `Corpus::destroy_recall_index()` on the registered corpus (if any).
    ///   2. Calls `VectorStore::destroy_all_vectors()` on the registered vector
    ///      store (if any), including the corpus's shared store for `.glk` estates.
    ///      This is the whole-estate precondition (R-239): every row in the estate's
    ///      vectors table belongs to the estate, and the estate is closed right after.
    ///      It is the one composed caller of `destroy_all_vectors`; every other
    ///      composed path is ownership-scoped.
    ///   3. If the handle is in the registry, calls `close` to drop every
    ///      per-estate registry entry, including the grant store, corpus/vector
    ///      references, and the storage Arc GLK retained for the handle. It flushes
    ///      nothing: LocusKit's `Estate::close()` is a no-op.
    ///
    /// Disposes of no key and rewrites no canonical row. BundleStore rows are
    /// not deleted (append-only invariant); verbatim content survives. The
    /// elevated `mootx01 db delete` removes the estate's files and keys.
    pub fn destroy(&mut self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        // Capture references to registered sub-stores before close() drops them
        // from the registry.
        let corpus = self.corpus_kits.get(handle).cloned();
        let vector_store = self.vector_stores.get(handle).cloned();

        // Step 1: Destroy Corpus recall index (BM25 + internal vectors) BEFORE
        // close(). close() drops self.storages[handle], which releases the GLK
        // Arc to the shared storage. Sub-store teardown must complete while the
        // storage connection is still open so corpus/vector SQL writes succeed.
        if let Some(c) = corpus {
            c.destroy_recall_index().map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("Corpus destroy failed: {}", e),
            })?;
        }

        // Step 2: Destroy the registered VectorStore vectors. WHOLE-ESTATE
        // PRECONDITION: every row in this estate's vectors table belongs to the
        // estate, so all of its derived vectors are in scope. Canonical drawer
        // and BundleStore rows are untouched. Recall-index lifecycle paths are
        // ownership-scoped and never call destroy_all_vectors.
        if let Some(vs) = vector_store {
            vs.destroy_all_vectors().map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("VectorStore destroy failed: {:?}", e),
            })?;
        }

        // Step 3: Close the estate (drops registry, grant store, corpus/vector
        // refs, and storage Arc). Sub-store teardown (steps 1–2) must complete
        // before this call.
        if self.registry.contains_key(handle) {
            self.close(handle)?;
        }

        Ok(())
    }
}
