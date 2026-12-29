use crate::signal_read::SignalReadError;
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;

impl EstateCoordinator {
    /// Each wing whose lexicon is not current, with its cohort revision,
    /// marked dirty; `None`, with nothing marked, when the walk gave way to
    /// foreground work before it finished.
    pub(crate) fn wing_lexicon_owed_wings(&self, handle: &EstateHandle,
                                          now_secs: i64) -> Result<Option<Vec<(String, String)>>, SignalReadError> {
        let corpus = self.corpus_for(handle)
            .ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, _, _) = corpus.scoped_lsa_resources();
        let store = WingLexiconStore::new(storage);
        let mut owed = Vec::new();
        let budget = self.wing_lexicon_budget();
        for (wing_id, _) in self.scoped_lsa_wings(handle)? {
            if self.duty_count_gives_way() {
                return Ok(None);
            }
            let cohort = self.wing_lexicon_cohort(handle, &wing_id, budget)?;
            let revision = Self::wing_lexicon_revision(&cohort, &wing_id);
            if !store.is_current(&wing_id, &revision)
                .map_err(|e| SignalReadError::Underlying(e.to_string()))? {
                let reason = if cohort.len() < 3 { "insufficientCohort" }
                    else if cohort.len() > budget { "budgetExceeded" } else { "changedCohort" };
                owed.push((wing_id, revision, reason));
            }
        }
        for (wing_id, _, reason) in &owed {
            store.mark_dirty(wing_id, reason, now_secs)
                .map_err(|e| SignalReadError::Underlying(e.to_string()))?;
        }
        Ok(Some(owed.into_iter().map(|(wing_id, revision, _)| (wing_id, revision)).collect()))
    }
}
