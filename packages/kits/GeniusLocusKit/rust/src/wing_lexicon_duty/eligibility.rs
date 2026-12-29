// EstateCoordinator: a wing's admitted cohort, its membership, its source documents and its revision.

use super::{wing_lexicon_documents_in, wing_lexicon_eligible_in};
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit::content::content_digest;
use corpus_kit_providers::wing_lexicon_store::WingLexiconDocument;

impl EstateCoordinator {
    pub(super) fn wing_lexicon_eligible(&self, handle: &EstateHandle, wing_id: &str,
                             max_documents: usize) -> Result<Vec<locus_kit::drawer::Drawer>, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        wing_lexicon_eligible_in(estate, wing_id, max_documents)
    }
    /// Whether a drawer is admitted to a wing lexicon cohort: a live drawer
    /// in state 3 or below at sensitivity 0 or 16.
    pub(super) fn wing_lexicon_admits(drawer: &locus_kit::drawer::Drawer) -> bool {
        let state = drawer.adjective_bitmap & 0x3f;
        let sensitivity = (drawer.adjective_bitmap >> 6) & 0x3f;
        state <= 3 && (sensitivity == 0 || sensitivity == 16) && drawer.tombstoned_at.is_none()
    }
    /// The wing's admitted membership (id, state, tier per admitted drawer,
    /// in id order): what a rebuild's still-current check compares, one
    /// indexed wing read and no second resolution of every source record. A
    /// drawer's content is immutable per id (`LocusDrawerContentSource`), so
    /// the same membership is the same cohort.
    pub(super) fn wing_lexicon_membership(eligible: &[locus_kit::drawer::Drawer]) -> Vec<(String, i64)> {
        eligible.iter().map(|d| (d.id.clone(), d.adjective_bitmap & 0xfff)).collect()
    }
    pub(super) fn wing_lexicon_documents(&self, handle: &EstateHandle, eligible: &[locus_kit::drawer::Drawer])
        -> Result<Vec<WingLexiconDocument>, SignalReadError> {
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        wing_lexicon_documents_in(&corpus, eligible)
    }
    pub(crate) fn wing_lexicon_cohort(&self, handle: &EstateHandle, wing_id: &str,
                           max_documents: usize) -> Result<Vec<WingLexiconDocument>, SignalReadError> {
        let eligible = self.wing_lexicon_eligible(handle, wing_id, max_documents)?;
        self.wing_lexicon_documents(handle, &eligible)
    }
    pub(crate) fn wing_lexicon_revision(cohort: &[WingLexiconDocument], wing_id: &str) -> String {
        let identities = cohort.iter().map(|d| format!("{}:{}:{}:{}:{}", d.id, d.revision, d.digest,
            d.raw_state, d.raw_sensitivity)).collect::<Vec<_>>().join("\n");
        content_digest(&format!("{}\n{identities}", wing_id.to_lowercase()))
    }
}
