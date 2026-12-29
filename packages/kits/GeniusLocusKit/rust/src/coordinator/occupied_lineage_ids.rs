//! `EstateCoordinator::occupied_lineage_ids`: Which of `lineage_ids` the estate addressed by
//! `handle` already carries: a lineage is occupied when any drawer row of any kind (live,
//! withdrawn, erased, absorbed) carries it.

use super::*;

impl EstateCoordinator {
    // MARK: - occupied_lineage_ids

    /// Which of `lineage_ids` the estate addressed by `handle` already
    /// carries: a lineage is occupied when any drawer row of any kind (live,
    /// withdrawn, erased, absorbed) carries it. An indexed lookup of only the
    /// asked lineages (`Estate::occupied_lineage_ids`), so the cost is
    /// O(asked lineages), never O(estate).
    ///
    /// The B-1-compliant GLK passthrough VaultKit's JSON-import resume
    /// check reaches the store through.
    ///
    /// A handle not in the registry is `EstateNotOpen`; a quiesced or draining
    /// estate is `EstateQuiesced`.
    pub fn occupied_lineage_ids(
        &self,
        handle: &EstateHandle,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<locus_kit::drawer_store::LineageOccupancy, VerbDispatchError> {
        if !self.registry.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let estate = self.estate_for_verb(handle)?;
        estate
            .occupied_lineage_ids(lineage_ids)
            .map_err(|e| VerbDispatchError::from(remap("occupiedLineageIDs", "", e)))
    }
}
