use super::*;

impl EstateCoordinator {
    pub(crate) fn prepare_retrain_work(&self, handle: &EstateHandle, now: i64) -> Option<RetrainWork> {
        self.basis_retrain_began(handle);
        let Some(corpus) = self.corpus_kits.get(handle).cloned() else {
            self.record_retrain_outcome(handle, true);
            self.basis_retrain_ended(handle);
            return None;
        };
        let span = self.open_derived_rebuild_span(handle);
        let observer = self.rebuild_progress_observers.borrow().get(handle).cloned();
        Some(RetrainWork { corpus, open: self.estate_open_reader(handle), budget: self.retraining_budget(), span, observer, now })
    }
}
