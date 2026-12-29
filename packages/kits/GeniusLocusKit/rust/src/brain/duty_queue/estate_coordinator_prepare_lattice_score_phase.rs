use super::{DutyModelPhase, DutyPaid};
use crate::coordinator::EstateCoordinator;
use crate::lattice_scoring::LatticeScoreWork;
use crate::local_execution_eligibility::LocalExecutionRequest;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn prepare_lattice_score_phase(&self, handle: &EstateHandle, now_millis: i64) -> DutyModelPhase {
        let Some(activation) = self.lattice_scorers.get(handle).cloned() else {
            return DutyModelPhase::Paid(DutyPaid::default());
        };
        match self.prepare_lattice_score_batch(handle, activation.scorer.as_ref(), &activation.catalog, &activation.policy,
            32, now_millis, LocalExecutionRequest::BackgroundBatch) {
            Ok(None) => DutyModelPhase::Paid(DutyPaid::default()),
            Ok(Some(batch)) => DutyModelPhase::LatticeScore(Ok(LatticeScoreWork { activation, batch })),
            Err(error) => DutyModelPhase::LatticeScore(Err(error)),
        }
    }
}
