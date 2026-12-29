use super::{build_wing_lexicon_in, wing_lexicon_documents_in, wing_lexicon_eligible_in};
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::wing_lexicon_store::WingLexiconBuildReport;

impl EstateCoordinator {
    pub fn rebuild_wing_lexicon(&self, handle: &EstateHandle, wing_id: &str,
                                now_secs: i64, max_documents: usize) -> Result<WingLexiconBuildReport, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let eligible = wing_lexicon_eligible_in(estate, wing_id, max_documents)?;
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let cohort = wing_lexicon_documents_in(&corpus, &eligible)?;
        build_wing_lexicon_in(estate, &corpus, wing_id, &cohort, &Self::wing_lexicon_membership(&eligible),
            now_secs, max_documents).map_err(signal_underlying)
    }
}
