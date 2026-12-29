use super::*;

impl EstateCoordinator {
    pub(crate) fn provider_train_owed(&self, handle: &EstateHandle) -> Result<bool, VerbDispatchError> {
        let (true, Some(corpus)) = (self.registry.contains_key(handle), self.corpus_kits.get(handle))
        else {
            return Ok(false);
        };
        corpus.provider_train_owed().map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "providerTrainOwed".to_string(),
                reason: e.to_string(),
            })
        })
    }
}
