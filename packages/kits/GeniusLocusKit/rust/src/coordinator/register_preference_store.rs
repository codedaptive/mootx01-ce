//! `EstateCoordinator::register_preference_store`: Register a `PreferenceStore` for the given
//! estate handle.

use super::*;

impl EstateCoordinator {
    /// Register a `PreferenceStore` for the given estate handle.
    ///
    /// The `matrixAware` recall lane reads this store to populate the
    /// `preference` score column during the `unionBest` scoring pass. The store
    /// must hold pre-trained per-drawer preference weights from the training
    /// daemon; the recall path performs candidate-frontier lookups only and never
    /// triggers synchronous preference model updates (spec §15).
    ///
    /// Re-registering replaces the existing entry. The `preference` column
    /// remains 0.0 when no store is registered — correct for a fresh estate.
    pub fn register_preference_store(
        &mut self,
        handle: &EstateHandle,
        store: Arc<dyn crate::recall::PreferenceStore>,
    ) {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.preference_stores.insert(*handle, store);
    }
}
