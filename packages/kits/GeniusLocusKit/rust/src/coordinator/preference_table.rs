//! `EstateCoordinator::preference_table`: The preferences table of the estate `handle` names.

use super::*;

impl EstateCoordinator {
    /// The preferences table of the estate `handle` names.
    pub fn preference_table(
        &self, handle: &EstateHandle,
    ) -> Result<crate::estate_preference_table::EstatePreferenceTable, GeniusLocusKitError> {
        self.storages
            .get(handle)
            .map(|storage| crate::estate_preference_table::EstatePreferenceTable::with_estate(
                Arc::clone(storage), uuid::Uuid::from_bytes(handle.estate_uuid)))
            .ok_or(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })
    }
}
