use super::*;

impl EstateCoordinator {
    pub(crate) fn commit_retrain(&self, handle: &EstateHandle, ran: RetrainRan) -> Result<bool, VerbDispatchError> {
        let RetrainRan { span, outcome, provider_train, progress } = ran;
        let provider_train = match provider_train {
            Err(ProviderTrainingStop::NotOpen) => {
                return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
            }
            Err(ProviderTrainingStop::Failed(error)) => Err(error),
            Ok(()) => Ok(()),
        };
        if let Some(progress) = progress {
            self.derived_rebuild_progress.borrow_mut().insert(*handle, progress);
        }
        self.close_derived_rebuild_span(handle, span);
        let failure = |e: corpus_kit::error::CorpusKitError| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "reindexCorpus".to_string(),
                reason: e.to_string(),
            })
        };
        let complete = outcome.map_err(|e| {
            self.basis_retrain_ended(handle);
            failure(e)
        })?;
        self.record_retrain_outcome(handle, complete);
        self.basis_retrain_ended(handle);
        if complete {
            self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::RetrainBasis);
        }
        provider_train.map_err(failure)?;
        Ok(complete)
    }
}
