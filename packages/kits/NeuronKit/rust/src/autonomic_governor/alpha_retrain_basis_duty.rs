use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{DutyRetrainOutcome, RetrainBasisReason};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use crate::dreaming_cycle::DreamingError;

use super::retrain_basis_duty_run::RetrainBasisDutyRun;
use super::run_retrain_basis_duty::run_retrain_basis_duty;

pub(super) fn alpha_retrain_basis_duty(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
) -> Box<dyn Fn(f64) -> Result<bool, DreamingError> + Send + Sync> {
    Box::new(move |now_secs| {
        let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_secs);
        match run_retrain_basis_duty(&coord, &handle, RetrainBasisReason::CensusDebt, now_millis, "ALPHA") {
            RetrainBasisDutyRun::Poisoned => Err(DreamingError::CoordinatorPoisoned),
            RetrainBasisDutyRun::DutyFailed(error) => Err(DreamingError::OperationFailed(format!("{error:?}"))),
            RetrainBasisDutyRun::Skipped => Ok(false),
            RetrainBasisDutyRun::Ran(outcome) => Ok(outcome == DutyRetrainOutcome::Completed),
        }
    })
}
