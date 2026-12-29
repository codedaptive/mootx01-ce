use uuid::Uuid;

use crate::error::{verb_dispatch_failure, VaultKitError};
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_store::LineageOccupancy;

use super::JsonImportBridge;

impl JsonImportBridge {

    pub fn occupied_lineage_ids(
        &self,
        handle: &EstateHandle,
        lineage_ids: &[Uuid],
    ) -> Result<LineageOccupancy, VaultKitError> {
        Self::occupied_lineage_ids_in(&lock_coordinator(&self.coordinator), handle, lineage_ids)
    }

    pub(super) fn occupied_lineage_ids_in(
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        lineage_ids: &[Uuid],
    ) -> Result<LineageOccupancy, VaultKitError> {
        coordinator
            .occupied_lineage_ids(handle, lineage_ids)
            .map_err(verb_dispatch_failure)
    }
}
