use super::*;

impl EstateCoordinator {
    pub fn basis_retrain_owed(&self, handle: &EstateHandle) -> Result<bool, VerbDispatchError> {
        let (true, Some(corpus)) = (self.registry.contains_key(handle), self.corpus_kits.get(handle))
        else {
            return Ok(false);
        };
        if self.last_reindex_completed.borrow().get(handle) == Some(&false) {
            return Ok(true);
        }
        corpus.basis_retrain_owed().map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "basisRetrainOwed".to_string(),
                reason: e.to_string(),
            })
        })
    }
}
