//! `EstateCoordinator::recall_proposals`: Recall proposal rows for the estate addressed by
//! `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - recall_proposals

    /// Recall proposal rows for the estate addressed by `handle`.
    ///
    /// Returns all proposals estate-wide, ordered by `filed_at` ascending.
    /// Delegates to `Estate::all_proposals`, the estate-wide read path.
    pub fn recall_proposals(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<locus_kit::proposal::Proposal>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate.all_proposals().map_err(|e| remap("recallProposals", "", e).into())
    }
}
