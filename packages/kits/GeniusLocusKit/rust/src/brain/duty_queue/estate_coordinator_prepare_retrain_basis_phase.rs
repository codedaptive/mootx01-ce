use super::{DutyKind, DutyModelPhase, DutyPaid, DutyRetrainOutcome, RetrainBasisReason};
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn prepare_retrain_basis_phase(&self, handle: &EstateHandle, now_millis: i64) -> DutyModelPhase {
        let reason = self.pending_retrain_reasons.borrow_mut().remove(handle).unwrap_or(RetrainBasisReason::CensusDebt);
        let owed = match reason {
            RetrainBasisReason::VocabularyDrift => Ok(true),
            RetrainBasisReason::CensusDebt => {
                if matches!(self.duty_debt_at(handle, DutyKind::RetrainBasis, now_millis), Ok(0)) {
                    return DutyModelPhase::Paid(DutyPaid::default());
                }
                self.basis_retrain_owed(handle)
            }
        };
        match (owed, self.corpus_for(handle)) {
            (Err(error), _) => DutyModelPhase::ProviderTrain(Err(format!("retrain debt: {error}"))),
            (Ok(true), _) => match self.prepare_retrain_work(handle, now_millis) {
                Some(work) => DutyModelPhase::RetrainBasis(work, reason),
                None => DutyModelPhase::Paid(DutyPaid {
                    units: 1, advanced: true, retrain_outcome: DutyRetrainOutcome::Completed, ..DutyPaid::default() }),
            },
            (Ok(false), Some(corpus)) => DutyModelPhase::ProviderTrain(Ok((corpus, self.estate_open_reader(handle), now_millis))),
            (Ok(false), None) => DutyModelPhase::Paid(DutyPaid::default()),
        }
    }
}
