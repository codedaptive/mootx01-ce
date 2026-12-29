use super::WingLexiconWork;
use crate::brain::duty_queue::DutyKind;
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    pub(crate) fn prepare_wing_lexicon_work(&self, handle: &EstateHandle, now_millis: i64)
        -> Result<WingLexiconWork, SignalReadError> {
        let owed = self.duty_owed_scopes(handle, DutyKind::WingLexicon, now_millis)
            .map_err(signal_underlying)?;
        let estate = self.estate_for(handle).map_err(signal_underlying)?.clone();
        let held = self.duty_census.borrow().get(handle).map(|census| owed.iter()
            .filter_map(|wing| census.held_wing_refusals.get(wing).map(|entry| (wing.clone(), entry.clone())))
            .collect()).unwrap_or_default();
        Ok(WingLexiconWork { owed, estate, corpus: self.corpus_for(handle), budget: self.wing_lexicon_budget(), held,
            now_millis })
    }
}
