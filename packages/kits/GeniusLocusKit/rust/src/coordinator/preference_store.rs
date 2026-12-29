//! `EstateCoordinator::preference_store`: The `PreferenceStore` registered for `handle`, if any.

use super::*;

impl EstateCoordinator {
    /// The `PreferenceStore` registered for `handle`, if any. The `matrixAware`
    /// recall path reads this to populate the `preference` score column.
    pub fn preference_store(
        &self,
        handle: &EstateHandle,
    ) -> Option<&Arc<dyn crate::recall::PreferenceStore>> {
        self.preference_stores.get(handle)
    }
}
