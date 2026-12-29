// `FactExtractionBatchWork::peer_result_settles`: whether a peer result this
// device accepted settles a source here.

use super::FactExtractionBatchWork;

impl FactExtractionBatchWork {
    /// Whether a peer result this device accepted settles `drawer` here
    /// All of these must hold:
    /// - this device's acceptance pointer for the source's current work key
    ///   (typed when the host is shaped) names a complete result
    ///   (`CompleteWithResults` or `CompleteEmpty`);
    /// - that result's provider recipe id is this device's active recipe, so
    ///   bit 28 keeps meaning "settled under the active recipe";
    /// - the pointer's rank is at least the rank this device's own
    ///   publication would carry (`LOCAL_PUBLICATION_RANK`), so a rank-0
    ///   baseline receiver profile never settles a source.
    /// A pointer that fails to read (a corrupt or mismatched pointer) never
    /// settles: the source stays owed and the duty extracts it.
    pub(super) fn peer_result_settles(&self, drawer: &locus_kit::drawer::Drawer) -> bool {
        use crate::derivations::{DerivationOutcome, FactDerivationAdapter};
        let work = if self.extractor.as_shaped().is_some() {
            FactDerivationAdapter::typed_work_key(&self.estate_id, drawer)
        } else {
            FactDerivationAdapter::work_key(&self.estate_id, drawer)
        };
        let Ok(Some((accepted, rank))) = self.derivations.accepted_with_quality_rank(&work) else { return false };
        matches!(accepted.outcome, DerivationOutcome::CompleteWithResults | DerivationOutcome::CompleteEmpty)
            && accepted.provider_recipe_id == self.recipe_id
            && rank >= FactDerivationAdapter::LOCAL_PUBLICATION_RANK
    }
}
