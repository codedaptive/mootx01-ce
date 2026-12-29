use super::*;

impl EstateCoordinator {
    /// Rebuilds the estate's BM25 and dense lanes from current content: `Ok(true)` for a full retrain or no registered corpus, `Ok(false)` when a backstop kept the serving basis (degraded), bracketed by `basis_retrain_began` and `basis_retrain_ended` on every exit.
    pub fn reindex_corpus(&self, handle: &EstateHandle, now: i64) -> Result<bool, VerbDispatchError> {
        match self.prepare_retrain_work(handle, now) {
            None => Ok(true),
            Some(work) => self.commit_retrain(handle, run_retrain_model(work)),
        }
    }
}
