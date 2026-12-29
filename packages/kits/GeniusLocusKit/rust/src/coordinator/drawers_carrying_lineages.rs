//! `EstateCoordinator::drawers_carrying_lineages`: Every drawer row, fully hydrated and of any
//! state, carrying one of `lineage_ids` in the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - drawers_carrying_lineages

    /// Every drawer row, fully hydrated and of any state, carrying one of
    /// `lineage_ids` in the estate addressed by `handle`. An indexed lookup
    /// of only the asked lineages (`Estate::drawers_carrying_lineages`), so
    /// the cost is O(rows carrying them), never O(estate).
    ///
    /// The B-1-compliant GLK passthrough VaultKit's resumable JSON import
    /// reads already-present records through.
    ///
    /// A handle not in the registry is `EstateNotOpen`; a quiesced or draining
    /// estate is `EstateQuiesced`.
    pub fn drawers_carrying_lineages(
        &self,
        handle: &EstateHandle,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<Vec<locus_kit::drawer::Drawer>, VerbDispatchError> {
        if !self.registry.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let estate = self.estate_for_verb(handle)?;
        estate
            .drawers_carrying_lineages(lineage_ids)
            .map_err(|e| VerbDispatchError::from(remap("drawersCarryingLineages", "", e)))
    }
}
