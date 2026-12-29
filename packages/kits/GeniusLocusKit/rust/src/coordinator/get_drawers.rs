//! `EstateCoordinator::get_drawers`: Batch drawer fetch by id — direct hydration (tier filters are
//! a DEFAULT-search effect only).

use super::*;

impl EstateCoordinator {
    /// Batch drawer fetch by id — direct hydration (tier filters are a
    /// DEFAULT-search effect only). Reached through the coordinator surface (B-1).
    pub fn get_drawers(
        &self,
        handle: &EstateHandle,
        ids: &[&str],
    ) -> Result<Vec<locus_kit::drawer::Drawer>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .get_drawers(ids)
            .map_err(|e| remap("getDrawers", "", e).into())
    }
}
